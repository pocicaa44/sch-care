<script lang="ts">
	import Icon from './Icon.svelte';

	let {
		mode,
		title,
		description,
		actionLabel,
		actionHref,
		onAction,
		rows = 4
	}: {
		mode: 'loading' | 'empty' | 'error';
		title?: string;
		description?: string;
		actionLabel?: string;
		actionHref?: string;
		onAction?: () => void;
		rows?: number;
	} = $props();
</script>

{#if mode === 'loading'}
	<div class="card p-5" role="status" aria-live="polite" aria-label={title ?? 'Memuat data'}>
		<p class="sr-only">{title ?? 'Memuat data...'}</p>
		<div class="space-y-3">
			{#each Array(rows) as _row, idx (idx)}
				<div
					class="h-12 w-full animate-pulse rounded-lg"
					style="background-color: var(--color-surface-elevated);"
				></div>
			{/each}
		</div>
	</div>
{:else if mode === 'error'}
	<div
		class="card flex flex-col items-start gap-3 p-6 sm:flex-row sm:items-center sm:justify-between"
		role="alert"
		style="border-color: var(--color-danger);"
	>
		<div class="flex items-start gap-3">
			<span
				class="mt-0.5 inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-lg"
				style="background-color: var(--color-danger-soft); color: var(--color-danger-ink);"
			>
				<Icon name="alert" size={18} />
			</span>
			<div>
				<h2 class="text-sm font-semibold" style="color: var(--color-text-primary);">
					{title ?? 'Gagal memuat data'}
				</h2>
				<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
					{description ?? 'Periksa koneksi jaringan lalu coba muat ulang.'}
				</p>
			</div>
		</div>
		{#if onAction}
			<button type="button" class="btn-outline shrink-0" onclick={onAction}>
				<Icon name="refresh" size={16} />
				<span>{actionLabel ?? 'Coba lagi'}</span>
			</button>
		{/if}
	</div>
{:else}
	<div class="card flex flex-col items-center justify-center px-6 py-12 text-center">
		<span
			class="inline-flex h-11 w-11 items-center justify-center rounded-lg"
			style="background-color: var(--color-surface-elevated); color: var(--color-text-secondary);"
		>
			<Icon name="report" size={20} />
		</span>
		<h2 class="mt-4 text-base font-semibold" style="color: var(--color-text-primary);">
			{title ?? 'Belum ada data'}
		</h2>
		<p class="mt-1 max-w-md text-sm" style="color: var(--color-text-secondary);">
			{description ?? 'Data akan muncul di sini setelah tersedia.'}
		</p>
		{#if actionHref && actionLabel}
			<a href={actionHref} class="btn-primary mt-5">
				<span>{actionLabel}</span>
			</a>
		{:else if onAction && actionLabel}
			<button type="button" class="btn-outline mt-5" onclick={onAction}>
				<span>{actionLabel}</span>
			</button>
		{/if}
	</div>
{/if}
