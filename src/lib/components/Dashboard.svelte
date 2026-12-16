<script lang="ts">
	import Icon from './Icon.svelte';
	import AppCard from './AppCard.svelte';
	import LogPanel from './LogPanel.svelte';
	import { store } from '$lib/store.svelte';

	let {
		ondialog,
		onsettings
	}: {
		ondialog: (editing: { id: number } | null) => void;
		onsettings: () => void;
	} = $props();

	let removeId = $state<number | null>(null);
	let activeId = $state<number | null>(null);

	const ciOn = $derived(store.system?.coreIsolation === 1);

	async function launch(id: number) {
		activeId = id;
		await store.launch(id);
	}

	async function confirmRemove() {
		if (removeId == null) return;
		const id = removeId;
		removeId = null;
		await store.deleteApp(id);
	}
</script>

<div class="flex h-full min-h-0 flex-col gap-4 px-7 py-6">
	<!-- page head -->
	<div class="flex w-full shrink-0 items-end justify-between gap-4">
		<div class="min-w-0">
			<h1 class="font-display text-[19px] leading-tight font-bold tracking-[-0.02em] text-fg">Launchers</h1>
			<p class="mt-0.5 text-[12px] text-fg-muted">
				{store.apps.length} configured · DSE off → launch → DSE on
			</p>
		</div>
		<div class="flex shrink-0 items-center gap-2">
			<button type="button" class="btn primary" onclick={() => ondialog(null)}>
				<Icon name="plus" size={13} /> Add launcher
			</button>
			<button type="button" class="btn" onclick={onsettings}>
				<Icon name="settings" size={13} /> Settings
			</button>
		</div>
	</div>

	{#if ciOn}
		<div class="notice flex shrink-0 items-start justify-between gap-3 border border-border-strong border-l-2 border-l-danger bg-bg-elevated px-3.5 py-2.5 text-[12.5px] text-fg">
			<span>Core Isolation (Memory Integrity) is ON — the DSE bypass cannot apply until it is off and the PC has restarted.</span>
			<button type="button" class="btn ghost sm shrink-0" onclick={() => store.restoreDse()}>Re-enable DSE</button>
		</div>
	{/if}

	<div class="flex min-h-0 flex-1 gap-4">
		<!-- launcher list: 30% -->
		<div class="flex min-h-0 w-[30%] min-w-[260px] max-w-[360px] shrink-0 flex-col">
			{#if store.apps.length === 0}
				<div class="card grid min-h-0 flex-1 place-items-center">
					<div class="max-w-[260px] text-center">
						<div class="mx-auto mb-3 grid h-10 w-10 place-items-center rounded-[5px] border border-border bg-surface text-fg-subtle">
							<Icon name="grid" size={17} />
						</div>
						<p class="text-[13px] font-semibold text-fg">No launcher yet</p>
						<p class="mt-1 text-[11.5px] leading-relaxed text-fg-muted">Add the exe the .cmd used to hard-code.</p>
						<button type="button" class="btn primary sm mt-3" onclick={() => ondialog(null)}>
							<Icon name="plus" size={11} /> Add launcher
						</button>
					</div>
				</div>
			{:else}
				<div class="-mr-1.5 flex min-h-0 flex-1 flex-col gap-1.5 overflow-y-auto pr-1.5">
					{#each store.apps as app (app.id)}
						<AppCard
							{app}
							busy={store.status.busy}
							active={activeId === app.id}
							onlaunch={() => launch(app.id)}
							onedit={() => ondialog({ id: app.id })}
							onremove={() => (removeId = app.id)}
							onstop={() => store.stop(app.id)}
						/>
					{/each}
				</div>
			{/if}
		</div>

		<!-- live output: ~70% -->
		<div class="flex min-h-0 min-w-0 flex-1 flex-col">
			<LogPanel />
		</div>
	</div>
</div>

{#if removeId != null}
	{@const target = store.apps.find((a) => a.id === removeId)}
	<div class="fixed inset-0 z-50 grid place-items-center bg-black/60" role="presentation">
		<div class="card fade-up w-[380px] p-4">
			<p class="text-[13px] font-semibold text-fg">Remove launcher?</p>
			<p class="mt-1 text-[11.5px] text-fg-muted">Only the card goes — nothing on disk is touched.</p>
			<p class="mono my-3 truncate rounded-[3px] border border-border bg-bg px-2.5 py-1.5 text-[11px] text-fg-muted">{target?.name}</p>
			<div class="flex justify-end gap-2">
				<button type="button" class="btn ghost" onclick={() => (removeId = null)}>Cancel</button>
				<button type="button" class="btn danger" onclick={confirmRemove}>
					<Icon name="trash" size={12} /> Remove
				</button>
			</div>
		</div>
	</div>
{/if}
