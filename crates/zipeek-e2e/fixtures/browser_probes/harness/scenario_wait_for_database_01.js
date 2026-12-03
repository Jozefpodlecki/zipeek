
return [...document.querySelectorAll('[data-database-state]')].map(node => ({state:node.dataset.databaseState,
    message:node.textContent.slice(0,200)}));
