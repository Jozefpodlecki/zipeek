
const i = document.querySelector('.app-backdrop img');
const root = document.querySelector('#root');
return !!i && !!root && i.complete && i.naturalWidth > 0 && !root.contains(i) &&
    getComputedStyle(i).display !== 'none';
