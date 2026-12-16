<script lang="ts">
	import { icons, type IconName } from '$lib/icons';

	let {
		name,
		size = 16,
		stroke = 1.75,
		class: cls = ''
	}: { name: IconName; size?: number; stroke?: number; class?: string } = $props();

	const shape = $derived((icons[name] ?? icons.info)() as Record<string, unknown>);
	const fill = $derived((shape.fill as string | undefined) ?? 'none');
	const strokeAttr = $derived((shape.stroke as string | undefined) ?? 'currentColor');
	const path = $derived((shape.d as string) ?? '');
</script>

<svg
	width={size}
	height={size}
	viewBox="0 0 24 24"
	fill={fill}
	stroke={strokeAttr}
	stroke-width={stroke}
	stroke-linecap="round"
	stroke-linejoin="round"
	class={cls}
	aria-hidden="true"
>
	<path d={path} />
</svg>
