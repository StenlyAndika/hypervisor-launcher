<script lang="ts">
	import Icon from './Icon.svelte';

	let {
		open = $bindable(false),
		editing = null as null | { id: number },
		apps = [] as { id: number; name: string; path: string; args: string }[],
		onSaved
	}: {
		open?: boolean;
		editing?: null | { id: number };
		apps?: { id: number; name: string; path: string; args: string }[];
		onSaved: () => Promise<void> | void;
	} = $props();

	type Draft = { id: number; name: string; path: string; args: string };
	const empty = (): Draft => ({ id: 0, name: '', path: '', args: '' });

	let draft = $state<Draft>(empty());
	let error = $state('');
	let busy = $state(false);

	$effect(() => {
		if (!open) return;
		error = '';
		if (editing) {
			const a = apps.find((x) => x.id === editing!.id);
			draft = a ? { id: a.id, name: a.name, path: a.path, args: a.args } : empty();
		} else {
			draft = empty();
		}
	});

	async function pickExe() {
		const { open: dialogOpen } = await import('@tauri-apps/plugin-dialog');
		const file = await dialogOpen({
			title: 'Pick the loader / game executable',
			multiple: false,
			directory: false,
			filters: [{ name: 'Programs', extensions: ['exe', 'bat', 'cmd', 'lnk'] }]
		});
		if (typeof file !== 'string') return;
		draft.path = file;
		if (!draft.name.trim()) {
			draft.name = (file.split(/[\\/]/).pop() ?? '').replace(/\.(exe|bat|cmd|lnk)$/i, '');
		}
	}

	async function save() {
		error = '';
		if (!draft.name.trim()) return (error = 'Give the launcher a name.');
		if (!draft.path.trim()) return (error = 'Pick an executable.');
		busy = true;
		try {
			const { api } = await import('$lib/api');
			await api.saveApp({ ...draft });
			await onSaved();
			open = false;
		} catch (e) {
			error = String(e);
		} finally {
			busy = false;
		}
	}

	function onKey(e: KeyboardEvent) {
		if (e.key === 'Escape') open = false;
		if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) void save();
	}
</script>

<svelte:window onkeydown={onKey} />

{#if open}
	<div class="fixed inset-0 z-50 grid place-items-center bg-black/60 p-6" role="presentation">
		<div class="card fade-up w-[520px] max-w-full">
			<header class="card-head">
				<div class="flex items-center gap-2">
					<Icon name={editing ? 'pencil' : 'plus'} size={14} class="text-accent" />
					<span class="card-title">{editing ? 'Edit launcher' : 'Add launcher'}</span>
				</div>
			</header>

			<div class="flex flex-col gap-4 px-5 py-4">
				<label class="flex flex-col gap-1.5">
					<span class="kicker">Name</span>
					<input class="input" placeholder="PBZ" bind:value={draft.name} />
				</label>

				<label class="flex flex-col gap-1.5">
					<span class="kicker">Loader / game executable</span>
					<div class="flex gap-2">
						<input class="input mono !text-[11.5px]" placeholder="C:\Games\PBZ.exe" bind:value={draft.path} />
						<button type="button" class="btn shrink-0" onclick={pickExe}>
							<Icon name="folder" size={13} /> Browse
						</button>
					</div>
				</label>

				<label class="flex flex-col gap-1.5">
					<span class="kicker">Arguments (optional)</span>
					<input class="input mono !text-[11.5px]" placeholder="-dx11" bind:value={draft.args} />
				</label>

				{#if error}
					<p class="border border-danger/40 bg-danger/10 px-3 py-2 text-[12px] text-danger">{error}</p>
				{/if}
			</div>

			<footer class="flex justify-end gap-2 border-t border-border px-5 py-3">
				<button type="button" class="btn ghost" onclick={() => (open = false)}>Cancel</button>
				<button type="button" class="btn primary" disabled={busy} onclick={save}>
					<Icon name="check" size={12} />
					{editing ? 'Save' : 'Add'}
				</button>
			</footer>
		</div>
	</div>
{/if}
