<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import { formatDateTime, safeInternalPath } from '$lib/format';
	import type { NotificationListResponse } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let data = $state<NotificationListResponse>({ items: [], unread_count: 0 });
	let unreadOnly = $state(false);

	async function load() {
		loading = true;
		error = '';
		try {
			data = await apiFetch<NotificationListResponse>(
				`/api/v1/notifications?limit=50&unread_only=${unreadOnly}`
			);
			appState.unreadNotifications = data.unread_count;
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memuat notifikasi.';
		} finally {
			loading = false;
		}
	}

	async function markReadAndOpen(id: string, link: string | null) {
		try {
			await apiFetch(`/api/v1/notifications/${id}/read`, { method: 'POST' });
			data.items = data.items.map((n) => (n.id === id ? { ...n, is_read: true } : n));
			data.unread_count = Math.max(0, data.unread_count - 1);
			appState.unreadNotifications = data.unread_count;
		} catch {
			// Still allow navigating to the target page.
		}
		if (link) {
			await goto(safeInternalPath(link));
		}
	}

	async function markAllRead() {
		try {
			await apiFetch('/api/v1/notifications/read-all', { method: 'POST' });
			data.items = data.items.map((n) => ({ ...n, is_read: true }));
			data.unread_count = 0;
			appState.unreadNotifications = 0;
			appState.pushToast('success', 'Semua notifikasi ditandai sudah dibaca.');
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			appState.pushToast('error', eObj?.message ?? 'Gagal memperbarui notifikasi.');
		}
	}

	$effect(() => {
		void load();
	});
</script>

<svelte:head>
	<title>Notifikasi | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-3xl space-y-5">
	<div class="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">Notifikasi</h1>
			<p class="mt-1 text-sm tabular-nums" style="color: var(--color-text-secondary);">
				{data.unread_count} notifikasi belum dibaca.
			</p>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			<label class="inline-flex min-h-[44px] items-center gap-2 px-2 text-sm" style="color: var(--color-text-primary);">
				<input type="checkbox" bind:checked={unreadOnly} onchange={() => load()} class="h-4 w-4" />
				<span>Belum dibaca saja</span>
			</label>
			<button type="button" class="btn-outline" disabled={data.unread_count === 0} onclick={markAllRead}>
				Tandai Semua Dibaca
			</button>
		</div>
	</div>

	{#if loading}
		<StateView mode="loading" title="Memuat notifikasi..." rows={4} />
	{:else if error}
		<StateView mode="error" description={error} onAction={load} />
	{:else if data.items.length === 0}
		<StateView
			mode="empty"
			title={unreadOnly ? 'Tidak ada notifikasi belum dibaca' : 'Belum ada notifikasi'}
			description="Pemberitahuan perubahan status, tanggapan admin, dan keberatan akan tampil di sini."
		/>
	{:else}
		<ul class="card divide-y" style="border-color: var(--color-border);">
			{#each data.items as item (item.id)}
				<li style="border-color: var(--color-border); background-color: {item.is_read ? 'transparent' : 'var(--color-primary-soft)'};">
					<button
						type="button"
						onclick={() => markReadAndOpen(item.id, item.link_url)}
						class="flex w-full items-start gap-3 p-4 text-left transition-colors hover:opacity-90"
					>
						<span class="mt-0.5 shrink-0" style="color: {item.is_read ? 'var(--color-text-secondary)' : 'var(--color-primary)'};">
							<Icon name="bell" size={18} />
						</span>
						<span class="min-w-0 flex-1">
							<span class="flex flex-wrap items-center justify-between gap-2">
								<span class="text-sm font-semibold" style="color: var(--color-text-primary);">
									{item.title}
								</span>
								<span class="text-xs tabular-nums" style="color: var(--color-text-secondary);">
									{formatDateTime(item.created_at)}
								</span>
							</span>
							<span class="mt-1 block text-sm" style="color: var(--color-text-secondary);">
								{item.body}
							</span>
						</span>
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</div>
