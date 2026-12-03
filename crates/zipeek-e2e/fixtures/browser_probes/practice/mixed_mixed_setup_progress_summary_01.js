
window.mixedClock=100000;
Date.now=()=>window.mixedClock;
Object.defineProperty(crypto,'getRandomValues',{configurable:true,value:bytes=>{bytes.fill(0);
bytes[0]=1;
return bytes;
}});
