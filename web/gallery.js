// The gallery viewer: opens a render in a dialog, with zoom and arrow keys. Without this script,
// or with a modifier key, each frame stays a plain link to the full image.

/** @param {string} id @returns {any} The markup has every id used here. */
const get = (id) => document.getElementById(id);
/** @type {NodeListOf<HTMLAnchorElement>} */
const frames = document.querySelectorAll('.works a');
const viewer = document.querySelector('dialog');
let index = 0;

// Show the image at its actual size, centred, or fit it to the window. The button names the
// other mode. The page supplies the translated word in data-fit.
function zoom(actual) {
  get('full').classList.toggle('actual', actual);
  get('zoom').textContent = actual ? get('zoom').dataset.fit : '100%';
  const pan = get('pan');
  pan.scrollTo((pan.scrollWidth - pan.clientWidth) / 2, (pan.scrollHeight - pan.clientHeight) / 2);
}

// Show a frame by position. Positions wrap around at both ends.
function show(next) {
  index = (next + frames.length) % frames.length;
  const frame = frames[index];
  const title = frame.querySelector('h3').textContent;
  const alt = frame.querySelector('img').alt;
  get('title').textContent = title;
  get('description').textContent = index + 1 + ' / ' + frames.length + ' · ' + title + ' — ' + alt;
  get('full').alt = alt;
  get('full').src = get('download').href = frame.href;
  zoom(false);
}

frames.forEach(
  (frame, i) =>
    (frame.onclick = (event) => {
      if (event.metaKey || event.ctrlKey || event.shiftKey) return;
      event.preventDefault();
      show(i);
      viewer.showModal();
    }),
);
document.querySelectorAll('[data-step]').forEach((/** @type {HTMLElement} */ button) => {
  button.onclick = () => show(index + Number(button.dataset.step));
});
get('close').onclick = () => viewer.close();
get('zoom').onclick = get('full').onclick = () => zoom(!get('full').classList.contains('actual'));
document.addEventListener('keydown', (event) => {
  if (event.altKey || event.metaKey || event.ctrlKey) return;
  if (!viewer.open) return;
  // Here the arrow keys scroll the enlarged image.
  if (get('full').classList.contains('actual') && event.target === get('pan')) return;
  const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
  if (!step) return;
  event.preventDefault();
  show(index + step);
});
