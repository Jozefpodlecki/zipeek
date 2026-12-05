const workspace = document.querySelector('[data-writing-practice-workspace]');
const canvas = workspace?.querySelector('[data-hanzi-canvas]');
const prompt = workspace?.querySelector('[data-writing-word-prompt]');
const controls = workspace?.querySelector('[data-hanzi-writing-controls]');
const slot = workspace?.querySelector('[data-hanzi-completion-slot]');
if (!canvas || !prompt || !controls || !slot) return false;
const c = canvas.getBoundingClientRect();
const p = prompt.getBoundingClientRect();
const t = controls.getBoundingClientRect();
const s = slot.getBoundingClientRect();
const active = prompt.querySelector('[data-writing-active-character]');
if (active?.dataset.writingActiveCharacter !== canvas.dataset.hanziCharacter) return false;
return Math.abs(c.width - c.height) <= 2 && c.width <= 401 && c.width >= 159 &&
    p.right <= c.left + 1 && t.top >= c.bottom - 1 &&
    Math.max(t.bottom, s.bottom) <= window.innerHeight + 1 &&
    document.documentElement.scrollHeight <= document.documentElement.clientHeight + 1 &&
    document.body.scrollHeight <= window.innerHeight + 1 &&
    !workspace.querySelector('[data-hanzi-training-progress]');
