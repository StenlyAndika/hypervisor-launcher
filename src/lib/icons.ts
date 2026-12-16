// Inline SVG icon set (lucide-style geometry, no dependency).
type Props = { size?: number; class?: string; stroke?: number };

const base = (size: number) => ({
	width: size,
	height: size,
	viewBox: '0 0 24 24',
	fill: 'none',
	stroke: 'currentColor',
	'stroke-width': 1.75,
	'stroke-linecap': 'round',
	'stroke-linejoin': 'round'
});

export const icons = {
	// Layout
	grid: (p: Props = {}) => ({ d: 'M3 3h7v7H3zM14 3h7v7h-7zM14 14h7v7h-7zM3 14h7v7H3z' }),
	terminal: () => ({ d: 'M4 17l6-5-6-5M12 19h8' }),
	settings: () => ({
		d: 'M12 15a3 3 0 100-6 3 3 0 000 6zM19.4 15a1.7 1.7 0 00.3 1.9l.1.1a2 2 0 11-2.8 2.8l-.1-.1a1.7 1.7 0 00-1.9-.3 1.7 1.7 0 00-1 1.5V21a2 2 0 11-4 0v-.1a1.7 1.7 0 00-1.1-1.5 1.7 1.7 0 00-1.9.3l-.1.1a2 2 0 11-2.8-2.8l.1-.1a1.7 1.7 0 00.3-1.9 1.7 1.7 0 00-1.5-1H3a2 2 0 110-4h.1a1.7 1.7 0 001.5-1.1 1.7 1.7 0 00-.3-1.9l-.1-.1a2 2 0 112.8-2.8l.1.1a1.7 1.7 0 001.9.3H9a1.7 1.7 0 001-1.5V3a2 2 0 114 0v.1a1.7 1.7 0 001 1.5 1.7 1.7 0 001.9-.3l.1-.1a2 2 0 112.8 2.8l-.1.1a1.7 1.7 0 00-.3 1.9V9a1.7 1.7 0 001.5 1H21a2 2 0 110 4h-.1a1.7 1.7 0 00-1.5 1z'
	}),
	// Actions
	play: () => ({ d: 'M5 3l14 9-14 9V3z', fill: 'currentColor', stroke: 'none' }),
	plus: () => ({ d: 'M12 5v14M5 12h14' }),
	stop: () => ({ d: 'M5 5h14v14H5z', fill: 'currentColor', stroke: 'none' }),
	pencil: () => ({ d: 'M17 3a2.8 2.8 0 014 4L7.5 20.5 2 22l1.5-5.5L17 3z' }),
	trash: () => ({ d: 'M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6M10 11v5M14 11v5' }),
	copy: () => ({ d: 'M9 9h10v10H9zM5 15H4V4h11v1' }),
	refresh: () => ({ d: 'M21 12a9 9 0 11-3-6.7M21 3v6h-6' }),
	x: () => ({ d: 'M6 6l12 12M18 6L6 18' }),
	check: () => ({ d: 'M20 6L9 17l-5-5' }),
	chevronRight: () => ({ d: 'M9 6l6 6-6 6' }),
	shieldOff: () => ({ d: 'M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10zM9 9l6 6M15 9l-6 6' }),
	shield: () => ({ d: 'M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z' }),
	folder: () => ({ d: 'M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v8a2 2 0 01-2 2H5a2 2 0 01-2-2V7z' }),
	file: () => ({ d: 'M14 3v5h5M14 3H6a1 1 0 00-1 1v16a1 1 0 001 1h12a1 1 0 001-1V8l-5-5z' }),
	cpu: () => ({ d: 'M9 9h6v6H9zM4 9h2M4 15h2M18 9h2M18 15h2M9 4v2M15 4v2M9 18v2M15 18v2M6 6h12v12H6z' }),
	bolt: () => ({ d: 'M13 2L4 14h6l-1 8 9-12h-6l1-8z' }),
	alert: () => ({ d: 'M12 3l9 16H3l9-16zM12 9v5M12 17h.01' }),
	info: () => ({ d: 'M12 22a10 10 0 100-20 10 10 0 000 20zM12 16v-5M12 8h.01' }),
	lock: () => ({ d: 'M6 11h12v10H6zM8 11V7a4 4 0 018 0v4' }),
	search: () => ({ d: 'M11 19a8 8 0 100-16 8 8 0 000 16zM21 21l-4.3-4.3' }),
	external: () => ({ d: 'M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 01-1 1H5a1 1 0 01-1-1V7a1 1 0 011-1h5' }),
	drag: () => ({ d: 'M9 6h.01M9 12h.01M9 18h.01M15 6h.01M15 12h.01M15 18h.01' }),
	// Window controls — 16px grid, 1.4px hairlines, matching the LARP chrome
	winMin: () => ({ d: 'M3.5 8.5h9', stroke: 'currentColor', fill: 'none' }),
	winMax: () => ({ d: 'M3.5 3.5h9v9h-9z', stroke: 'currentColor', fill: 'none' }),
	winRestore: () => ({
		d: 'M3.2 5h7.8v7.8H3.2zM5.5 5V3.8h6.8v6.8h-1.2',
		stroke: 'currentColor',
		fill: 'none'
	}),
	winClose: () => ({ d: 'M4 4l8 8M12 4l-8 8', stroke: 'currentColor', fill: 'none' })
} satisfies Record<string, (p?: Props) => Record<string, unknown>>;

export type IconName = keyof typeof icons;

export function iconProps(name: IconName, size = 16, stroke = 1.75) {
	const shape = icons[name]() as Record<string, unknown>;
	return { ...base(size), 'stroke-width': stroke, ...shape };
}
