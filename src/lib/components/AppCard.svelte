<script lang="ts">
	import Icon from './Icon.svelte';
	import type { LauncherApp } from '$lib/types';

	let {
		app,
		busy,
		active,
		onlaunch,
		onedit,
		onremove,
		onstop
	}: {
		app: LauncherApp;
		busy: boolean;
		active: boolean;
		onlaunch: () => void;
		onedit: () => void;
		onremove: () => void;
		onstop: () => void;
	} = $props();
</script>

<!-- One role per row: icon, name, launch. Edit/remove only show on hover. -->
<div
	class="group flex items-center gap-2.5 rounded-[5px] border px-2 py-2 transition-colors duration-150
		{active ? 'border-border-strong bg-surface' : 'border-border bg-bg-elevated hover:border-border-strong'}"
>
	<!-- real exe icon, letter fallback -->
	<div class="grid h-7 w-7 shrink-0 place-items-center overflow-hidden rounded-[4px]">
		{#if app.icon}
			<img
				src={app.icon}
				alt=""
				class="h-7 w-7 object-contain"
				onerror={(e) => ((e.currentTarget as HTMLImageElement).style.display = 'none')}
			/>
		{:else}
			<span class="grid h-7 w-7 place-items-center rounded-[4px] border border-border bg-surface text-[11px] font-bold text-fg-muted">
				{(app.name.trim()[0] ?? '?').toUpperCase()}
			</span>
		{/if}
	</div>

	<div class="min-w-0 flex-1">
		<p class="truncate text-[12.5px] font-semibold text-fg">{app.name}</p>
		{#if app.missing}
			<p class="truncate text-[10px] text-danger">file not found</p>
		{:else}
			<p class="mono truncate text-[10px] text-fg-subtle" title={app.path}>{app.exe}</p>
		{/if}
	</div>

	{#if app.running}
		<span class="pill ok shrink-0">Running</span>
	{/if}

	<div class="flex shrink-0 items-center gap-0.5">
		<button
			type="button"
			title="Edit"
			aria-label="Edit launcher"
			onclick={onedit}
			class="btn ghost icon-only opacity-0 group-hover:opacity-100"
		>
			<Icon name="pencil" size={11} />
		</button>
		<button
			type="button"
			title="Remove"
			aria-label="Remove launcher"
			onclick={onremove}
			class="btn ghost icon-only opacity-0 group-hover:opacity-100 hover:!text-danger"
		>
			<Icon name="trash" size={11} />
		</button>
		{#if app.running}
			<button
				type="button"
				onclick={onstop}
				title="Close the game (force-closes after 4 s)"
				class="btn danger sm w-[66px] shrink-0"
			>
				<Icon name="stop" size={9} />
				Stop
			</button>
		{:else}
			<button
				type="button"
				disabled={busy || app.missing}
				onclick={onlaunch}
				title="Launch"
				class="btn primary sm w-[66px] shrink-0"
			>
				<Icon name="play" size={9} />
				Play
			</button>
		{/if}
	</div>
</div>
