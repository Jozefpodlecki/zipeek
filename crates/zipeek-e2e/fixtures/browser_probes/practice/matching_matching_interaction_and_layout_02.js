
const nodes = [...document.querySelectorAll('[data-match-side]')];
return Array.isArray(window.matchNodes) && nodes.length > 0 &&
    nodes.length === window.matchNodes.length &&
    nodes.every((node, index) => node === window.matchNodes[index]);
