<script lang="ts">
	import Icon from './Icon.svelte';

	let {
		page,
		totalPages,
		total,
		onPage
	}: {
		page: number;
		totalPages: number;
		total: number;
		onPage: (next: number) => void;
	} = $props();
</script>

{#if total > 0}
	<div class="mt-5 flex flex-col items-center justify-between gap-3 sm:flex-row">
		<p class="text-xs tabular-nums" style="color: var(--color-text-secondary);">
			Halaman <strong style="color: var(--color-text-primary);">{page}</strong> dari
			<strong style="color: var(--color-text-primary);">{totalPages}</strong> ({total} data)
		</p>
		<div class="flex items-center gap-2">
			<button
				type="button"
				class="btn-outline"
				disabled={page <= 1}
				onclick={() => onPage(page - 1)}
			>
				<Icon name="chevron-left" size={16} />
				<span>Sebelumnya</span>
			</button>
			<button
				type="button"
				class="btn-outline"
				disabled={page >= totalPages}
				onclick={() => onPage(page + 1)}
			>
				<span>Berikutnya</span>
				<Icon name="chevron-right" size={16} />
			</button>
		</div>
	</div>
{/if}
