const world = document.querySelector('[data-component="courses-world"]');
const main = document.querySelector('[data-component="main-content"]');
if (!world || !main) return false;
const actual = world.getBoundingClientRect();
const expected = main.getBoundingClientRect();
const style = getComputedStyle(main);
return actual.width > 0 && actual.height > 0
  && ["left", "top", "right", "bottom"].every(edge => Math.abs(actual[edge] - expected[edge]) <= 1)
  && [style.paddingTop, style.paddingRight, style.paddingBottom, style.paddingLeft].every(value => parseFloat(value) === 0);
