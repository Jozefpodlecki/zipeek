
const expected=arguments[0];
const done=arguments[arguments.length-1];
const deadline=Date.now()+20000;
function poll(){const text=document.querySelector('[data-practice-step-progress]')?.textContent??'';
if(text.includes(expected)){done(true);
return;
}if(Date.now()>=deadline){done(false);
return;
}requestAnimationFrame(poll);
}poll();
