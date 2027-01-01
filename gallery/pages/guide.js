// Build the illustrated page from GUIDE.md in a detached document, so its
// links and images stay inert until the finished page is served.
({html, repo, base}) => {
  const template = document.createElement('template');
  template.innerHTML = `<article>${html}</article>`;
  const book = template.content.querySelector('article');
  const index = document.createElement('div');
  for (const heading of book.querySelectorAll('h2, h3')) {
    heading.id = heading.textContent.toLowerCase().replace(/[^\w\s-]/g, '').replace(/\s+/g, '-');
    const link = document.createElement('a');
    link.setAttribute('href', '#' + heading.id);
    link.className = heading.localName;
    link.textContent = heading.textContent;
    index.append(link);
  }

  // Each illustration column in Markdown becomes a figure that stacks on phones.
  for (const table of book.querySelectorAll('table:has(img)')) {
    const figures = document.createElement('div');
    figures.className = 'illustrations';
    const [titles, images, captions] = table.rows;
    if (titles.cells.length !== images.cells.length) throw Error('Unpaired illustrations');
    for (const [i, cell] of [...titles.cells].entries()) {
      const title = cell.querySelector('a'), link = images.cells[i].querySelector('a');
      if (title.getAttribute('href') !== link.getAttribute('href')) {
        throw Error('Image and title link to different examples for ' + title.textContent);
      }
      const figure = document.createElement('figure');
      const label = document.createElement('span');
      label.append(...title.childNodes);
      link.append(label);
      figure.append(link);
      if (captions) {
        const caption = document.createElement('figcaption');
        caption.append(...captions.cells[i].childNodes);
        figure.append(caption);
      }
      figures.append(figure);
    }
    table.replaceWith(figures);
  }

  const files = new Set();
  function local(url) {
    if (url.startsWith(base)) return url.slice(base.length) || './';
    if (/^(?:#|[a-z]+:)/i.test(url)) return url;
    const [path] = url.split(/[?#]/);
    files.add(path);
    if (/\.(webp|svg)$/.test(path)) return 'illustrations/' + path.split('/').at(-1);
    return `${repo}/blob/main/${url}`;
  }
  for (const link of book.querySelectorAll('a')) {
    const href = link.getAttribute('href');
    if (href.endsWith('?raw=true') && link.textContent) link.download = '';
    link.setAttribute('href', local(href));
  }
  for (const image of book.querySelectorAll('img')) {
    image.loading = 'lazy';
    image.setAttribute('src', local(image.getAttribute('src')));
  }
  return {contents: index.outerHTML, article: book.outerHTML, files: [...files]};
}
