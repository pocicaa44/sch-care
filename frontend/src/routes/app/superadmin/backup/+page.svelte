<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import { formatBytes, formatDateTime } from '$lib/format';
	import type { BackupRecordItem } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let items = $state<BackupRecordItem[]>([]);

	$effect(() => {
		if (appState.authChecked && appState.user && appState.user.role !== 'superadmin') {
			void goto('/app', { replaceState: true });
		}
	});

	async function load() {
		loading = true;
		error = '';
		try {
			items = await apiFetch<BackupRecordItem[]>('/api/v1/superadmin/backups');
		} catch (err: unknown) {
			error = (err as { message?: string })?.message ?? 'Gagal memuat status backup.';
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (appState.user?.role === 'superadmin') void load();
	});
</script>

<svelte:head>
	<title>Status Backup | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-5">
	<div>
		<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">Status Backup</h1>
		<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
			Backup database PostgreSQL dan file lampiran dijalankan otomatis oleh systemd timer di server produksi, lalu diverifikasi checksum SHA-256 sebelum dicatat di sini.
		</p>
	</div>

	{#if loading}
		<StateView mode="loading" title="Memuat riwayat backup..." rows={4} />
	{:else if error}
		<StateView mode="error" description={error} onAction={load} />
	{:else if items.length === 0}
		<StateView
			mode="empty"
			title="Belum ada catatan backup"
			description="Aktifkan deploy/sch-care-backup.timer di server Debian 13 agar backup harian otomatis dan pemeriksaan integritas mulai tercatat."
		/>
	{:else}
		<div class="card overflow-x-auto">
			<table class="w-full min-w-[760px] border-collapse text-left text-xs">
				<thead>
					<tr class="border-b font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
						<th class="px-4 py-3">Waktu Mulai</th>
						<th class="px-4 py-3">Jenis</th>
						<th class="px-4 py-3">Hasil</th>
						<th class="px-4 py-3">Integritas</th>
						<th class="px-4 py-3">Ukuran</th>
						<th class="px-4 py-3">Referensi / Checksum</th>
					</tr>
				</thead>
				<tbody>
					{#each items as b (b.id)}
						<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
							<td class="px-4 py-2.5 tabular-nums whitespace-nowrap">{formatDateTime(b.started_at)}</td>
							<td class="px-4 py-2.5 capitalize">{b.backup_type}</td>
							<td class="px-4 py-2.5 capitalize font-medium">{b.result}</td>
							<td class="px-4 py-2.5 capitalize">{b.integrity_status}</td>
							<td class="px-4 py-2.5 tabular-nums">{formatBytes(b.size_bytes)}</td>
							<td class="px-4 py-2.5 max-w-[260px] truncate">
								{b.storage_ref ?? '-'}
								{#if b.checksum_sha256}
									<span class="block text-[11px]" style="color: var(--color-text-secondary);">sha256: {b.checksum_sha256.slice(0, 16)}...</span>
								{/if}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
</div>
