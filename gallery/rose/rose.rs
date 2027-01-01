//! Draw a rose window. One call site in the loop makes all twelve petals.

fn main() {
    println!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-120 -120 240 240" style="background:#1e1e2e">"##
    );
    println!("<title>Rose window with twelve petals</title>");
    println!(r##"<g fill="none" stroke="#f9e2af" stroke-linejoin="round">"##);
    rim();
    for i in 0..12 {
        petal(i);
    }
    centre();
    println!("</g></svg>");
}

fn rim() {
    ring(114, "#313244");
    ring(110, "#1e1e2e");
    ring(96, "#45475a");
}

fn petal(i: usize) {
    let angle = i * 30;
    let glass = ["#89b4fa", "#94e2d5", "#cba6f7"][i % 3];
    println!(r#"<g transform="rotate({angle})">"#);
    println!(r#"<path fill="{glass}" d="M0 -13 Q-32 -76 0 -94 Q32 -76 0 -13Z"/>"#);
    println!(r##"<path fill="#313244" d="M0 -25 L-9 -66 L0 -84 L9 -66Z"/>"##);
    jewel(-66, 7);
    jewel(-103, 4);
    println!("</g>");
}

fn centre() {
    ring(24, "#1e1e2e");
    ring(20, "#f38ba8");
    jewel(0, 16);
}

fn ring(radius: i32, colour: &str) {
    println!(r#"<circle r="{radius}" fill="{colour}"/>"#);
}

fn jewel(y: i32, size: i32) {
    println!(r#"<g transform="translate(0 {y}) scale({size})">"#);
    println!(
        r##"<path fill="#f9e2af" stroke="none" d="M0 -1 Q0 0 1 0 Q0 0 0 1 Q0 0 -1 0 Q0 0 0 -1Z"/>"##
    );
    println!("</g>");
}
