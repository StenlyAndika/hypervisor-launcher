<script lang="ts">
	import Icon from './Icon.svelte';
	import type { Settings } from '$lib/types';
	import { store } from '$lib/store.svelte';

	let { open = $bindable(false) }: { open?: boolean } = $props();

	let draft = $state<Settings | null>(null);
	let dirty = $state(false);

	$effect(() => {
		if (open && store.settings && (!draft || !dirty)) draft = { ...store.settings };
	});

	async function pickKvc() {
		const { open: dialogOpen } = await import('@tauri-apps/plugin-dialog');
		const f = await dialogOpen({ title: 'Locate kvc.exe', multiple: false, filters: [{ name: 'kvc', extensions: ['exe'] }] });
		if (typeof f === 'string' && draft) {
			draft.kvcPath = f;
			dirty = true;
		}
	}

	async function pickMsi() {
		const { open: dialogOpen } = await import('@tauri-apps/plugin-dialog');
		const f = await dialogOpen({ title: 'Locate MSIAfterburner.exe', multiple: false, filters: [{ name: 'Programs', extensions: ['exe'] }] });
		if (typeof f === 'string' && draft) {
			draft.msiPath = f;
			dirty = true;
		}
	}

	async function save() {
		if (!draft) return;
		await store.saveSettings({ ...draft });
		await store.refreshSystem();
		dirty = false;
		open = false;
	}
</script>

{#if open && draft}
	<div class="fixed inset-0 z-40 bg-black/45" role="presentation" onclick={() => (open = false)}></div>
	<aside class="fade-up fixed top-0 right-0 z-50 flex h-full w-[400px] flex-col border-l border-border bg-bg-elevated">
		<header class="card-head">
			<div class="flex items-center gap-2">
				<Icon name="settings" size={14} class="text-accent" />
				<span class="card-title">Settings</span>
			</div>
			<button type="button" class="btn ghost icon-only" onclick={() => (open = false)}>
				<Icon name="x" size={13} />
			</button>
		</header>

		<div class="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-5 py-4">
			<section class="flex flex-col gap-2">
				<h3 class="kicker">Pipeline (.cmd steps)</h3>

				<div class="flex items-center justify-between gap-4">
					<span class="text-[12.5px] text-fg">Close MSI Afterburner during the bypass</span>
					<button
						type="button"
						class="switch"
						role="switch"
						aria-checked={draft.handleMsi}
						aria-label="Close MSI Afterburner during the bypass"
						onclick={() => { draft!.handleMsi = !draft!.handleMsi; dirty = true; }}
					></button>
				</div>

				<div class="flex items-center justify-between gap-4">
					<span class="text-[12.5px] text-fg">Launch countdown</span>
					<div class="flex items-center gap-1">
						<button type="button" class="btn sm icon-only" onclick={() => { draft!.countdownSecs = Math.max(0, draft!.countdownSecs - 1); dirty = true; }}>−</button>
						<span class="mono w-9 text-center text-[12px] text-fg">{draft.countdownSecs}s</span>
						<button type="button" class="btn sm icon-only" onclick={() => { draft!.countdownSecs = Math.min(30, draft!.countdownSecs + 1); dirty = true; }}>+</button>
					</div>
				</div>

				<div class="flex items-center justify-between gap-4">
					<span class="text-[12.5px] text-fg">kvc timeout</span>
					<div class="flex items-center gap-1">
						<button type="button" class="btn sm icon-only" onclick={() => { draft!.kvcTimeoutSecs = Math.max(20, draft!.kvcTimeoutSecs - 30); dirty = true; }}>−</button>
						<span class="mono w-11 text-center text-[12px] text-fg">{draft.kvcTimeoutSecs}s</span>
						<button type="button" class="btn sm icon-only" onclick={() => { draft!.kvcTimeoutSecs = Math.min(600, draft!.kvcTimeoutSecs + 30); dirty = true; }}>+</button>
					</div>
				</div>
			</section>

			<section class="flex flex-col gap-2 border-t border-border pt-4">
				<h3 class="kicker">Paths</h3>
				<div class="rounded-[5px] border border-border bg-bg px-3 py-2">
					<p class="text-[12px] font-semibold text-fg">kvc.exe</p>
					<p class="mono truncate text-[10.5px] {draft.kvcPath ? 'text-fg-subtle' : 'text-danger'}">{draft.kvcPath || 'not found'}</p>
					<button type="button" class="btn ghost sm mt-1" onclick={pickKvc}>Browse…</button>
				</div>
				<div class="rounded-[5px] border border-border bg-bg px-3 py-2">
					<p class="text-[12px] font-semibold text-fg">MSIAfterburner.exe</p>
					<p class="mono truncate text-[10.5px] text-fg-subtle">{draft.msiPath || 'not set'}</p>
					<button type="button" class="btn ghost sm mt-1" onclick={pickMsi}>Browse…</button>
				</div>
			</section>

			<section class="flex flex-col gap-1.5 border-t border-border pt-4">
				<h3 class="kicker">System</h3>
				<div class="flex justify-between text-[12px]"><span class="text-fg-muted">Core Isolation</span>
					<span class={store.system?.coreIsolation === 1 ? 'text-danger' : 'text-ok'}>{store.system?.coreIsolationLabel ?? '—'}</span></div>
				<div class="flex justify-between text-[12px]"><span class="text-fg-muted">Elevation</span>
					<span class={store.system?.elevated ? 'text-ok' : 'text-warn'}>{store.system?.elevated ? 'Administrator' : 'Standard'}</span></div>
				<div class="flex justify-between gap-3 text-[12px]"><span class="text-fg-muted">Config</span>
					<span class="mono selectable truncate text-[10px] text-fg-subtle" title={store.system?.configPath}>{store.system?.configPath}</span></div>
			</section>
		</div>

		<footer class="flex justify-end gap-2 border-t border-border px-5 py-3">
			<button type="button" class="btn ghost" onclick={() => (open = false)}>Cancel</button>
			<button type="button" class="btn primary" disabled={!dirty} onclick={save}>
				<Icon name="check" size={12} /> Save
			</button>
		</footer>
	</aside>
{/if}
