
const a=document.querySelector('[aria-label="Available characters"] .character-builder-hanzi');
const b=document.querySelector('[aria-label="Selected characters"] .character-builder-hanzi');
if (!a||!b) return null;
const aa=getComputedStyle(a), bb=getComputedStyle(b);
return {sameFont:aa.fontFamily===bb.fontFamily, sameSize:aa.fontSize===bb.fontSize};
