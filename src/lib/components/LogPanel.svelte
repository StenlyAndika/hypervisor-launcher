<script lang="ts">
	import Icon from './Icon.svelte';
	import { store } from '$lib/store.svelte';

	let box: HTMLDivElement | undefined = $state();

	$effect(() => {
		void store.log.length;
		if (box) box.scrollTop = box.scrollHeight;
	});

	async function copy() {
		const text = store.log.map((l) => `${l.time}  ${l.msg}`).join('\r\n');
		await navigator.clipboard.writeText(text);
	}
</script>

<section class="console-surface flex min-h-0 flex-1 flex-col">
	<header class="card-head">
		<div class="flex min-w-0 items-center gap-2">
			<span class="h-1.5 w-1.5 rounded-full {store.status.busy ? 'dot-busy bg-warn' : 'bg-ok'}"></span>
			<span class="card-title">Output</span>
			{#if store.status.busy}
				<span class="pill accent">{store.status.step}/{store.status.steps} {store.status.label}</span>
			{/if}
		</div>
		<div class="flex items-center gap-1">
			<button type="button" class="btn ghost icon-only" title="Copy log" onclick={copy}>
				<Icon name="copy" size={13} />
			</button>
			<button type="button" class="btn ghost icon-only" title="Clear" onclick={() => store.clearLog()}>
				<Icon name="x" size={13} />
			</button>
		</div>
	</header>

	<div bind:this={box} class="console-output">
		{#if store.log.length === 0}
			<p class="console-empty">No output yet — press Launch.</p>
		{:else}
			{#each store.log as line, i (i)}
				<div class="log-row" data-level={line.level}>
					<span class="log-time">{line.time}</span>
					<span class="log-msg">{line.msg}</span>
				</div>
			{/each}
		{/if}
	</div>
</section>
