
window.oldSummaryCanvas=document.querySelector('[data-summary-ring]');
window.entropy=0;
Object.defineProperty(crypto,'getRandomValues',{configurable:true,value:bytes=>{bytes.fill(0);
bytes[0]=window.entropy++;
return bytes;
}});
