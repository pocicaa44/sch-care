<script lang="ts">
	import { attachmentUrl } from '$lib/api';
	import type { AttachmentDto } from '$lib/types';
	import Icon from './Icon.svelte';

	let {
		images,
		index = $bindable<number | null>(null)
	}: {
		images: AttachmentDto[];
		index: number | null;
	} = $props();

	const active = $derived(index !== null && images[index] ? images[index] : null);

	function close() {
		index = null;
	}

	function prev() {
		if (index === null || images.length < 2) return;
		index = (index - 1 + images.length) % images.length;
	}

	function next() {
		if (index === null || images.length < 2) return;
		index = (index + 1) % images.length;
	}

	function onKeydown(e: KeyboardEvent) {
		if (index === null) return;
		if (e.key === 'Escape') close();
		if (e.key === 'ArrowLeft') prev();
		if (e.key === 'ArrowRight') next();
	}
</script>

<svelte:window onkeydown={onKeydown} />

{#if active && index !== null}
	<div
		class="fixed inset-0 z-50 flex flex-col items-center justify-center p-4"
		role="dialog"
		aria-modal="true"
		aria-label="Pratinjau foto"
		style="background-color: rgba(2, 6, 23, 0.88);"
	>
		<div class="mb-3 flex w-full max-w-4xl items-center justify-between text-white">
			<span class="text-sm tabular-nums">
				Foto {index + 1} dari {images.length} ({active.width}×{active.height} px)
			</span>
			<button
				type="button"
				onclick={close}
				aria-label="Tutup pratinjau foto"
				class="inline-flex h-11 w-11 items-center justify-center rounded-lg border border-white/30 bg-black/40 text-white hover:bg-black/60"
			>
				<Icon name="x" size={20} />
			</button>
		</div>

		<div class="relative flex max-h-[78dvh] w-full max-w-4xl items-center justify-center">
			{#if images.length > 1}
				<button
					type="button"
					onclick={prev}
					aria-label="Foto sebelumnya"
					class="mr-2 inline-flex h-11 w-11 shrink-0 items-center justify-center rounded-lg border border-white/30 bg-black/50 text-white hover:bg-black/75"
				>
					<Icon name="chevron-left" size={20} />
				</button>
			{/if}

			<img
				src={attachmentUrl(active.id, 'full')}
				alt="Lampiran laporan {index + 1}"
				width={active.width}
				height={active.height}
				class="max-h-[75dvh] w-auto max-w-full rounded-lg object-contain"
			/>

			{#if images.length > 1}
				<button
					type="button"
					onclick={next}
					aria-label="Foto berikutnya"
					class="ml-2 inline-flex h-11 w-11 shrink-0 items-center justify-center rounded-lg border border-white/30 bg-black/50 text-white hover:bg-black/75"
				>
					<Icon name="chevron-right" size={20} />
				</button>
			{/if}
		</div>
	</div>
{/if}
