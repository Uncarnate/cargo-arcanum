//! Headless WebDriver shared by the browser suite, Pages and the tour.
use anyhow::{Result, bail};
use futures_util::{FutureExt, StreamExt};
use serde_json::{Value, json};
use std::{
    env,
    path::Path,
    time::{Duration, Instant},
};
use tempfile::TempDir;
use thirtyfour::{
    bidi::{
        BrowsingContextId,
        modules::browsing_context::{SetViewport, Viewport},
        modules::emulation::{NetworkConditions, SetNetworkConditions},
    },
    common::capabilities::firefox::FirefoxPreferences,
    manager::BrowserKind,
    prelude::*,
};
use tokio::runtime::{Builder, Runtime};
use url::Url;

/// Each trial has its own browser profile, history and downloads. Start it only
/// once libtest-mimic has applied filters (in particular, never for `--list`).
pub struct Page {
    pub driver: WebDriver,
    pub rt: Runtime,
    pub downloads: TempDir,
    pub chrome: bool,
}

impl Page {
    pub fn launch(flags: &[&str]) -> Result<Self> {
        let rt = Builder::new_current_thread().enable_all().build()?;
        let downloads = tempfile::tempdir()?;
        let dir = downloads.path().canonicalize()?;
        let browser = env::var("ARCANUM_BROWSER").unwrap_or_else(|_| "chrome".into());
        let (mut managed, kind, binary) = match browser.as_str() {
            "chrome" | "chromium" => {
                let mut caps = DesiredCapabilities::chrome();
                caps.enable_bidi()?;
                caps.add_arg("--headless")?;
                caps.add_arg("--force-color-profile=srgb")?;
                for flag in flags {
                    caps.add_arg(flag)?;
                }
                if let Ok(path) = env::var("CHROME_BINARY") {
                    caps.set_binary(&path)?;
                }
                caps.add_experimental_option(
                    "prefs",
                    json!({
                        "download.default_directory": dir,
                        "download.prompt_for_download": false,
                        "plugins.always_open_pdf_externally": true
                    }),
                )?;
                (
                    WebDriver::managed(caps),
                    BrowserKind::Chrome,
                    "CHROMEDRIVER_BINARY",
                )
            }
            "firefox" => {
                let mut caps = DesiredCapabilities::firefox();
                caps.enable_bidi()?;
                caps.add_arg("-headless")?;
                if let Ok(path) = env::var("FIREFOX_BINARY") {
                    caps.set_firefox_binary(&path)?;
                }
                let mut prefs = FirefoxPreferences::new();
                prefs.set("browser.download.folderList", 2)?;
                prefs.set("browser.download.dir", &dir)?;
                prefs.set("browser.download.alwaysOpenPanel", false)?;
                prefs.set("pdfjs.disabled", true)?;
                prefs.set(
                    "browser.helperApps.neverAsk.saveToDisk",
                    "application/pdf,image/svg+xml,image/png,text/html",
                )?;
                caps.set_preferences(prefs)?;
                (
                    WebDriver::managed(caps),
                    BrowserKind::Firefox,
                    "GECKODRIVER_BINARY",
                )
            }
            _ => bail!("Set ARCANUM_BROWSER to chrome or firefox"),
        };
        if let Some(path) = env::var_os(binary) {
            managed = managed.driver_binary(kind, path);
        }
        let driver = rt.block_on(managed.into_future()).map_err(|err| {
            anyhow::anyhow!("Could not start {browser}. Install the browser and let thirtyfour fetch its driver, or set {binary}. {err}")
        })?;
        let page = Self {
            driver,
            rt,
            downloads,
            chrome: kind == BrowserKind::Chrome,
        };
        if page.chrome {
            page.cdp(
                "Browser.setDownloadBehavior",
                json!({
                    "behavior": "allow", "downloadPath": page.downloads.path().canonicalize()?
                }),
            );
        }
        page.viewport(1280, 720);
        page.offline(true)?;
        Ok(page)
    }

    pub fn offline(&self, offline: bool) -> Result<()> {
        self.rt.block_on(async {
            self.driver
                .bidi()
                .await?
                .send(SetNetworkConditions {
                    network_conditions: offline.then_some(NetworkConditions::Offline),
                    contexts: Some(vec![BrowsingContextId::from(
                        self.driver.window().await?.to_string(),
                    )]),
                    user_contexts: None,
                })
                .await?;
            Ok(())
        })
    }

    pub fn viewport(&self, width: u32, height: u32) {
        self.scale(width, height, 1.);
    }

    // BiDi can also set phone widths below Firefox's minimum window size.
    pub fn scale(&self, width: u32, height: u32, ratio: f64) {
        self.rt.block_on(async {
            let context = BrowsingContextId::from(self.driver.window().await.unwrap().to_string());
            self.driver
                .bidi()
                .await
                .unwrap()
                .send(SetViewport {
                    context,
                    viewport: Some(Viewport { width, height }),
                    device_pixel_ratio: Some(ratio),
                })
                .await
                .unwrap()
        });
        assert_eq!(self.js("[innerWidth,innerHeight]"), json!([width, height]));
    }

    #[track_caller]
    pub fn open(&self, url: &str) {
        self.rt.block_on(self.driver.goto(url)).unwrap();
        if url.starts_with("file:") {
            assert_eq!(
                self.js("location.protocol"),
                "file:",
                "The browser blocked a local drawing. Use a browser that allows file URLs."
            );
        }
    }

    #[track_caller]
    pub fn js(&self, expression: &str) -> Value {
        // Marionette runs executeScript in a sandbox. Evaluate in the page's
        // realm to see the viewer's top-level let/const bindings in both engines.
        self.rt
            .block_on(self.driver.execute(
                "return window.eval(arguments[0])",
                vec![json!(format!("({expression})"))],
            ))
            .unwrap_or_else(|err| {
                panic!(
                    "{}\n{err}",
                    expression.chars().take(500).collect::<String>()
                )
            })
            .json()
            .clone()
    }

    #[track_caller]
    pub fn wait(&self, expression: &str) {
        self.expect(
            &format!("Promise.resolve({expression}).then(Boolean)"),
            true,
        );
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        if let Err(error) = self.rt.block_on(self.driver.clone().quit()) {
            eprintln!("Closing WebDriver session failed {error}");
        }
    }
}

impl Page {
    /// Report script exceptions and stray network loads even if the trial
    /// navigates away before making its next assertion.
    pub fn verify(&self, test: impl FnOnce() -> Result<()>) -> Result<()> {
        let bidi = self.rt.block_on(self.driver.bidi())?;
        let mut events = bidi.subscribe_raw();
        self.rt
            .block_on(bidi.session().subscribe_many(
                ["log.entryAdded", "network.beforeRequestSent"].map(String::from),
            ))?;
        test()?;
        // Flush preceding browser events before draining the subscription.
        self.rt.block_on(self.driver.window())?;
        while let Some(Some(event)) = events.next().now_or_never() {
            let data = event.params;
            if event.method == "log.entryAdded" && data["type"] == "javascript" {
                bail!("Browser exception {}", data["text"]);
            }
            if let Some(url) = data["request"]["url"].as_str()
                && url.starts_with("http")
                && !url.starts_with("http://127.0.0.1:")
            {
                bail!("Unexpected request {url}");
            }
        }
        Ok(())
    }

    #[track_caller]
    pub fn file(&self, path: &Path, fragment: &str) {
        let mut url = Url::from_file_path(path.canonicalize().unwrap()).unwrap();
        if !fragment.is_empty() {
            url.set_fragment(Some(fragment));
        }
        self.open(url.as_str());
    }

    /// A draw can enqueue detail for yet another layer.
    #[track_caller]
    pub fn settled(&self) {
        self.wait("snapshot && !moving && !queue.size && !document.body.inert");
    }

    #[track_caller]
    pub fn call(&self, function: &str, arg: Value) -> Value {
        self.js(&format!("({function})({arg})"))
    }

    #[track_caller]
    pub fn expect(&self, expression: &str, expected: impl Into<Value>) {
        let expected = expected.into();
        let start = Instant::now();
        loop {
            let actual = self.js(expression);
            if actual == expected {
                return;
            }
            if start.elapsed() > Duration::from_secs(10) {
                panic!("Timed out waiting for {expression}\nexpected {expected}, got {actual}");
            }
            self.poll_delay();
        }
    }

    // Let the same runtime serve Pages assets and receive BiDi events while
    // waiting for a UI change or a file to arrive in the downloads directory.
    pub fn poll_delay(&self) {
        self.rt
            .block_on(async { tokio::time::sleep(Duration::from_millis(25)).await });
    }

    pub fn cdp(&self, method: &str, params: Value) -> Value {
        self.rt
            .block_on(self.driver.cdp().send_raw(method, params))
            .unwrap()
    }
}
