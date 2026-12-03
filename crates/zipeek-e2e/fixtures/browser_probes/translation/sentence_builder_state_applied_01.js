
        const source = document.querySelector(arguments[0]);
        const target = document.querySelector(arguments[1]);
        if (!source || !target) return false;
        const dataTransfer = new DataTransfer();
        source.dispatchEvent(new DragEvent('dragstart', {bubbles:true, cancelable:true, dataTransfer}));
        target.dispatchEvent(new DragEvent('dragover', {bubbles:true, cancelable:true, dataTransfer}));
        target.dispatchEvent(new DragEvent('drop', {bubbles:true, cancelable:true, dataTransfer}));
        source.dispatchEvent(new DragEvent('dragend', {bubbles:true, dataTransfer}));
        return true;
    