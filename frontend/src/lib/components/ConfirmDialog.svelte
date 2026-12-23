<script lang="ts">
	import { Dialog } from 'bits-ui';
	import Icon from './Icon.svelte';

	let {
		open = $bindable(false),
		title,
		description,
		confirmLabel = 'Konfirmasi',
		cancelLabel = 'Batal',
		destructive = false,
		busy = false,
		onConfirm
	}: {
		open: boolean;
		title: string;
		description: string;
		confirmLabel?: string;
		cancelLabel?: string;
		destructive?: boolean;
		busy?: boolean;
		onConfirm: () => void | Promise<void>;
	} = $props();
</script>

<Dialog.Root bind:open>
	<Dialog.Portal>
		<Dialog.Overlay
			class="fixed inset-0 z-50"
			style="background-color: var(--color-scrim);"
		/>
		<Dialog.Content
			class="fixed left-1/2 top-1/2 z-50 w-[calc(100%-32px)] max-w-md -translate-x-1/2 -translate-y-1/2 p-6"
			style="background-color: var(--color-surface); border: 1px solid var(--color-border); border-radius: var(--radius-dialog); box-shadow: var(--shadow-overlay);"
		>
			<div class="flex items-start justify-between gap-4">
				<Dialog.Title class="text-base font-semibold" style="color: var(--color-text-primary);">
					{title}
				</Dialog.Title>
				<Dialog.Close
					aria-label="Tutup dialog"
					class="inline-flex h-10 w-10 items-center justify-center rounded-lg"
					style="color: var(--color-text-secondary);"
				>
					<Icon name="x" size={18} />
				</Dialog.Close>
			</div>
			<Dialog.Description class="mt-2 text-sm leading-relaxed" style="color: var(--color-text-secondary);">
				{description}
			</Dialog.Description>
			<div class="mt-6 flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
				<Dialog.Close class="btn-outline" disabled={busy}>
					{cancelLabel}
				</Dialog.Close>
				<button
					type="button"
					class={destructive ? 'btn-danger' : 'btn-primary'}
					disabled={busy}
					onclick={onConfirm}
				>
					{busy ? 'Memproses...' : confirmLabel}
				</button>
			</div>
		</Dialog.Content>
	</Dialog.Portal>
</Dialog.Root>
