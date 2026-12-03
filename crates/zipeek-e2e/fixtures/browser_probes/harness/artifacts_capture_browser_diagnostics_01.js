
return JSON.stringify({
    route: location.pathname,
    fragmentRoute: location.hash.split('?')[0],
    console: (window.e2eDiagnostics || []).slice(-100),
    resources: performance.getEntriesByType('resource').map(resource => ({
        type: resource.initiatorType,
        duration: resource.duration,
        bytes: resource.transferSize
    }))
}, null, 2);
