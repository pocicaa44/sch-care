<script lang="ts">
	import { appState } from '$lib/auth.svelte';
	import Icon from './Icon.svelte';
</script>

{#if appState.toasts.length > 0}
	<div
		class="pointer-events-none fixed bottom-4 right-4 z-50 flex w-[calc(100%-32px)] max-w-sm flex-col gap-2"
		aria-live="polite"
	>
		{#each appState.toasts as t (t.id)}
			<div
				class="pointer-events-auto flex items-start gap-2.5 rounded-lg border p-3.5 text-sm"
				style="
					background-color: var(--color-surface);
					border-color: {t.kind === 'error' ? 'var(--color-danger)' : t.kind === 'success' ? 'var(--color-success)' : 'var(--color-border-strong)'};
					color: var(--color-text-primary);
					box-shadow: var(--shadow-overlay);
				"
			>
				<span
					class="mt-0.5 shrink-0"
					style="color: {t.kind === 'error' ? 'var(--color-danger-ink)' : t.kind === 'success' ? 'var(--color-success-ink)' : 'var(--color-primary)'};"
				>
					<Icon name={t.kind === 'error' ? 'alert' : t.kind === 'success' ? 'check' : 'bell'} size={17} />
				</span>
				<span class="flex-1 leading-snug">{t.text}</span>
				<button
					type="button"
					aria-label="Tutup pemberitahuan"
					class="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded"
					style="color: var(--color-text-secondary);"
					onclick={() => appState.dismissToast(t.id)}
				>
					<Icon name="x" size={14} />
				</button>
			</div>
		{/each}
	</div>
{/if}
