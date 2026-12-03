const SVG_BASE =
  'xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"';

function wrapSvg(body: string, className?: string): string {
  const cls = className ? ` class="${className}"` : '';
  return `<svg ${SVG_BASE}${cls}>${body}</svg>`;
}

export function sunIcon(className = 'icon'): string {
  return wrapSvg(
    `<circle cx="10" cy="10" r="3.25" />
     <path d="M10 2.5v1.75M10 15.75v1.75M2.5 10h1.75M15.75 10h1.75M4.7 4.7l1.24 1.24M14.06 14.06l1.24 1.24M15.3 4.7l-1.24 1.24M5.94 14.06L4.7 15.3" />`,
    className,
  );
}

export function monitorIcon(className = 'icon'): string {
  return wrapSvg(
    `<rect x="2.25" y="3.25" width="15.5" height="10.5" rx="1.75" />
     <path d="M7.25 16.75h5.5M10 13.75v3" />`,
    className,
  );
}

export function laptopIcon(className = 'icon'): string {
  return wrapSvg(
    `<rect x="3.5" y="3.75" width="13" height="9.25" rx="1.5" />
     <path d="M2 15.5h16" />`,
    className,
  );
}

export function contrastIcon(className = 'icon'): string {
  return wrapSvg(
    `<circle cx="10" cy="10" r="6.75" />
     <path d="M10 3.25v13.5" />
     <path d="M10 3.25a6.75 6.75 0 0 1 0 13.5Z" fill="currentColor" stroke="none" />`,
    className,
  );
}

export function volumeIcon(muted = false, className = 'icon'): string {
  if (muted) {
    return wrapSvg(
      `<path d="M3.25 8v4h2.85l3.65 3V5L6.1 8H3.25Z" />
       <path d="M13 8l4 4M17 8l-4 4" />`,
      className,
    );
  }
  return wrapSvg(
    `<path d="M3.25 8v4h2.85l3.65 3V5L6.1 8H3.25Z" />
     <path d="M12.75 7.75a3.5 3.5 0 0 1 0 4.5" />
     <path d="M15 5.5a6.5 6.5 0 0 1 0 9" />`,
    className,
  );
}

export function powerIcon(className = 'icon'): string {
  return wrapSvg(
    `<path d="M10 2.75v6.25" />
     <path d="M6.25 4.75a6.25 6.25 0 1 0 7.5 0" />`,
    className,
  );
}

export function refreshIcon(className = 'icon'): string {
  return wrapSvg(
    `<path d="M16.25 10a6.25 6.25 0 1 1-1.6-4.18" />
     <path d="M16.25 3.5v3.25H13" />`,
    className,
  );
}

export function settingsIcon(className = 'icon'): string {
  return wrapSvg(
    `<circle cx="10" cy="10" r="2.5" />
     <path d="M8.56 3.1a1.5 1.5 0 0 1 2.88 0l.23.95a5.8 5.8 0 0 1 1.38.57l.84-.51a1.5 1.5 0 0 1 2.04 2.04l-.51.84c.25.43.44.9.57 1.38l.95.23a1.5 1.5 0 0 1 0 2.88l-.95.23a5.8 5.8 0 0 1-.57 1.38l.51.84a1.5 1.5 0 0 1-2.04 2.04l-.84-.51a5.8 5.8 0 0 1-1.38.57l-.23.95a1.5 1.5 0 0 1-2.88 0l-.23-.95a5.8 5.8 0 0 1-1.38-.57l-.84.51a1.5 1.5 0 0 1-2.04-2.04l.51-.84a5.8 5.8 0 0 1-.57-1.38l-.95-.23a1.5 1.5 0 0 1 0-2.88l.95-.23c.13-.48.32-.95.57-1.38l-.51-.84a1.5 1.5 0 0 1 2.04-2.04l.84.51c.43-.25.9-.44 1.38-.57l.23-.95Z" />`,
    className,
  );
}

export function chevronDownIcon(className = 'icon'): string {
  return wrapSvg(`<path d="M5.25 7.75L10 12.5l4.75-4.75" />`, className);
}

export function linkIcon(className = 'icon'): string {
  return wrapSvg(
    `<path d="M8.5 11.5l3-3" />
     <path d="M10.75 6.5l1.5-1.5a2.65 2.65 0 0 1 3.75 3.75l-1.5 1.5" />
     <path d="M9.25 13.5l-1.5 1.5a2.65 2.65 0 0 1-3.75-3.75l1.5-1.5" />`,
    className,
  );
}

export function clearIcon(className = 'icon'): string {
  return wrapSvg(`<path d="M6 6l8 8M14 6l-8 8" />`, className);
}
