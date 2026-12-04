Object.defineProperty(navigator, 'userAgent', { configurable: true, value: arguments[0] });
Object.defineProperty(navigator, 'platform', { configurable: true, value: arguments[1] });
Object.defineProperty(navigator, 'userAgentData', { configurable: true, value: arguments[2] ?? undefined });
