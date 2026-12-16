<script lang="ts">
	import Icon from './Icon.svelte';
	import { store } from '$lib/store.svelte';

	let maximized = $state(false);

	async function minimize() {
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		await getCurrentWindow().minimize();
	}

	async function toggleMaximize() {
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		const w = getCurrentWindow();
		await w.toggleMaximize();
		maximized = await w.isMaximized();
	}

	async function close() {
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		await getCurrentWindow().close();
	}
</script>

<header
	class="titlebar flex h-9 shrink-0 items-center justify-between gap-3 border-b border-border bg-bg-elevated pl-3.5"
	data-tauri-drag-region
>
	<div class="flex min-w-0 items-center gap-2" data-tauri-drag-region>
		<span class="pointer-events-none grid place-items-center text-accent"><Icon name="cpu" size={16} /></span>
		<span class="pointer-events-none font-display text-[13px] font-bold tracking-[-0.02em] text-fg">
			Hypervisor Launcher
		</span>
		{#if store.status.busy}
			<span class="pill accent dot-busy">{store.status.label || 'Working'}</span>
		{/if}
	</div>

	<div class="flex min-w-0 items-center gap-1.5">
		{#if store.system}
			<span class="pill {store.system.elevated ? 'ok' : 'warn'}">
				<span class="h-1 w-1 rounded-full {store.system.elevated ? 'bg-ok' : 'bg-warn'}"></span>
				{store.system.elevated ? 'Admin' : 'Standard'}
			</span>
			<span class="pill {store.system.coreIsolation === 1 ? 'danger' : ''}">
				CI {store.system.coreIsolation === 1 ? 'ON' : 'OFF'}
			</span>
			<span class="pill {store.system.kvcFound ? '' : 'warn'}">
				{store.system.kvcFound ? 'kvc.exe' : 'kvc missing'}
			</span>
		{/if}
	</div>

	<div class="win-controls flex h-full items-stretch">
		<button type="button" class="win-btn" title="Minimize" aria-label="Minimize" onclick={minimize}>
			<svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d="M0 5h10" stroke="currentColor" stroke-width="1" /></svg>
		</button>
		<button type="button" class="win-btn" title={maximized ? 'Restore' : 'Maximize'} aria-label="Maximize" onclick={toggleMaximize}>
			{#if maximized}
				<svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1">
					<rect x="2.5" y="0.5" width="7" height="7" />
					<rect x="0.5" y="2.5" width="7" height="7" fill="var(--color-bg-elevated)" />
				</svg>
			{:else}
				<svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1">
					<rect x="0.5" y="0.5" width="9" height="9" />
				</svg>
			{/if}
		</button>
		<button type="button" class="win-btn close" title="Close" aria-label="Close" onclick={close}>
			<svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d="M0 0l10 10M10 0L0 10" stroke="currentColor" stroke-width="1" /></svg>
		</button>
	</div>
</header>

<style>
	.titlebar {
		/* the whole bar is a drag handle; interactive children opt out */
		-webkit-app-region: drag;
		user-select: none;
	}
	.win-controls {
		-webkit-app-region: no-drag;
	}
	.pill {
		-webkit-app-region: no-drag;
	}
	.win-btn {
		display: grid;
		place-items: center;
		width: 46px;
		height: 100%;
		border: 0;
		background: transparent;
		color: var(--color-fg-muted);
		transition:
			background var(--dur) var(--ease),
			color var(--dur) var(--ease);
		cursor: pointer;
	}
	.win-btn:hover {
		background: var(--color-surface-hover);
		color: var(--color-fg);
	}
	.win-btn.close:hover {
		background: #c42b1c;
		color: #ffffff;
	}
</style>
