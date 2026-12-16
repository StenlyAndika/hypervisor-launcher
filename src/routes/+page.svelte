<script lang="ts">
	import { onMount } from 'svelte';
	import Dashboard from '$lib/components/Dashboard.svelte';
	import AppDialog from '$lib/components/AppDialog.svelte';
	import SettingsDrawer from '$lib/components/SettingsDrawer.svelte';
	import TitleBar from '$lib/components/TitleBar.svelte';
	import { store } from '$lib/store.svelte';

	let dialogOpen = $state(false);
	let editing = $state<{ id: number } | null>(null);
	let settingsOpen = $state(false);

	function openDialog(e: { id: number } | null) {
		editing = e;
		dialogOpen = true;
	}

	onMount(() => {
		void store.init();
		return () => store.dispose();
	});
</script>

<div class="flex h-screen w-screen flex-col overflow-hidden bg-bg text-fg" style="position:fixed;inset:0">
	<TitleBar />

	<main class="flex min-h-0 flex-1 flex-col overflow-hidden">
		{#if !store.ready}
			<div class="grid h-full place-items-center">
				<span class="console-empty">Loading…</span>
			</div>
		{:else}
			<Dashboard ondialog={openDialog} onsettings={() => (settingsOpen = true)} />
		{/if}
	</main>

	<footer class="flex h-7 shrink-0 items-center gap-2 border-t border-border bg-bg-elevated px-3.5">
		<span class="h-1.5 w-1.5 rounded-full {store.status.busy ? 'dot-busy bg-warn' : 'bg-ok'}"></span>
		<span class="truncate text-[11px] text-fg-muted">
			{#if store.status.busy}
				Step {store.status.step}/{store.status.steps} · {store.status.label}
			{:else if store.system?.kvcFound}
				Ready
			{:else}
				Ready — kvc.exe not found
			{/if}
		</span>
		<span class="flex-1"></span>
		{#if store.system?.kvcPath}
			<span class="mono hidden truncate text-[10px] text-fg-subtle xl:block" title={store.system.kvcPath}>{store.system.kvcPath}</span>
		{/if}
		<span class="mono text-[10px] text-fg-subtle">v1.0.0</span>
	</footer>
</div>

<AppDialog bind:open={dialogOpen} {editing} apps={store.apps} onSaved={() => store.refreshApps()} />
<SettingsDrawer bind:open={settingsOpen} />
