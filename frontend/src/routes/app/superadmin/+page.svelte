<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import { formatBytes, formatDateTime, roleLabel } from '$lib/format';
	import type { SuperadminOverviewResponse } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let data = $state<SuperadminOverviewResponse | null>(null);

	$effect(() => {
		if (appState.authChecked && appState.user && appState.user.role !== 'superadmin') {
			void goto('/app', { replaceState: true });
		}
	});

	async function load() {
		loading = true;
		error = '';
		try {
			data = await apiFetch<SuperadminOverviewResponse>('/api/v1/superadmin/overview?period=monthly');
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memuat ringkasan sistem.';
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (appState.user?.role === 'superadmin') void load();
	});
</script>

<svelte:head>
	<title>Ringkasan Sistem | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-6">
	<div class="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">Ringkasan Sistem</h1>
			<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
				Ikhtisar akun pengguna, status backup terbaru, dan aktivitas audit penting.
			</p>
		</div>
		<div class="flex flex-wrap gap-2">
			<a href="/app/superadmin/pengguna" class="btn-outline">Kelola Pengguna</a>
			<a href="/app/superadmin/pengaturan" class="btn-primary">Pengaturan Sistem</a>
		</div>
	</div>

	{#if loading}
		<StateView mode="loading" title="Memuat ringkasan sistem..." rows={5} />
	{:else if error}
		<StateView mode="error" description={error} onAction={load} />
	{:else if data}
		<div class="grid grid-cols-1 gap-5 lg:grid-cols-2">
			<section class="card p-5">
				<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">Jumlah Akun per Role</h2>
				<div class="mt-3 overflow-x-auto">
					<table class="w-full border-collapse text-left text-sm">
						<thead>
							<tr class="border-b text-xs font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
								<th class="py-2">Role</th>
								<th class="py-2">Status</th>
								<th class="py-2 text-right">Jumlah</th>
							</tr>
						</thead>
						<tbody>
							{#each data.users_by_role as r (`${r.role}-${r.is_active}`)}
								<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
									<td class="py-2.5 font-medium">{roleLabel(r.role)}</td>
									<td class="py-2.5 text-xs">{r.is_active ? 'Aktif' : 'Nonaktif'}</td>
									<td class="py-2.5 text-right font-semibold tabular-nums">{r.count}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>

			<section class="card p-5">
				<div class="flex items-center justify-between gap-2">
					<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">Backup Terbaru</h2>
					<a href="/app/superadmin/backup" class="text-xs font-semibold hover:underline" style="color: var(--color-primary);">Riwayat backup</a>
				</div>
				{#if !data.latest_backup}
					<p class="mt-3 text-sm" style="color: var(--color-text-secondary);">
						Belum ada catatan backup terverifikasi. Pastikan systemd timer backup sudah dikonfigurasi di server produksi.
					</p>
				{:else}
					<dl class="mt-3 grid grid-cols-2 gap-3 text-sm">
						<div><dt class="text-xs" style="color: var(--color-text-secondary);">Jenis</dt><dd class="font-medium capitalize">{data.latest_backup.backup_type}</dd></div>
						<div><dt class="text-xs" style="color: var(--color-text-secondary);">Hasil</dt><dd class="font-medium capitalize">{data.latest_backup.result}</dd></div>
						<div><dt class="text-xs" style="color: var(--color-text-secondary);">Integritas</dt><dd class="font-medium capitalize">{data.latest_backup.integrity_status}</dd></div>
						<div><dt class="text-xs" style="color: var(--color-text-secondary);">Ukuran</dt><dd class="font-medium tabular-nums">{formatBytes(data.latest_backup.size_bytes)}</dd></div>
						<div class="col-span-2"><dt class="text-xs" style="color: var(--color-text-secondary);">Waktu Mulai</dt><dd class="tabular-nums">{formatDateTime(data.latest_backup.started_at)}</dd></div>
					</dl>
				{/if}
			</section>
		</div>

		<section class="card p-5">
			<div class="flex items-center justify-between gap-2">
				<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">Statistik Kategori &amp; Lokasi</h2>
				<a href="/app/superadmin/master" class="text-xs font-semibold hover:underline" style="color: var(--color-primary);">Kelola master data</a>
			</div>
			<div class="mt-4 grid grid-cols-1 gap-5 md:grid-cols-2">
				<div>
					<h3 class="mb-2 text-xs font-semibold" style="color: var(--color-text-secondary);">Per Kategori</h3>
					{#if data.operational.by_category.length === 0}
						<p class="text-sm" style="color: var(--color-text-secondary);">Belum ada laporan.</p>
					{:else}
						<ul class="divide-y text-sm" style="border-color: var(--color-border);">
							{#each data.operational.by_category as c (c.label)}
								<li class="flex justify-between py-2">
									<span>{c.label}</span>
									<span class="font-semibold tabular-nums">{c.count}</span>
								</li>
							{/each}
						</ul>
					{/if}
				</div>
				<div>
					<h3 class="mb-2 text-xs font-semibold" style="color: var(--color-text-secondary);">Per Lokasi</h3>
					{#if data.operational.by_location.length === 0}
						<p class="text-sm" style="color: var(--color-text-secondary);">Belum ada laporan.</p>
					{:else}
						<ul class="divide-y text-sm" style="border-color: var(--color-border);">
							{#each data.operational.by_location as l (l.label)}
								<li class="flex justify-between py-2">
									<span>{l.label}</span>
									<span class="font-semibold tabular-nums">{l.count}</span>
								</li>
							{/each}
						</ul>
					{/if}
				</div>
			</div>
		</section>

		<section class="card p-5">
			<div class="flex items-center justify-between gap-2">
				<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">Aktivitas Audit Terbaru</h2>
				<a href="/app/superadmin/audit" class="text-xs font-semibold hover:underline" style="color: var(--color-primary);">Lihat semua audit</a>
			</div>
			{#if data.recent_audits.length === 0}
				<p class="mt-3 text-sm" style="color: var(--color-text-secondary);">Belum ada catatan audit.</p>
			{:else}
				<div class="mt-3 overflow-x-auto">
					<table class="w-full min-w-[600px] border-collapse text-left text-sm">
						<thead>
							<tr class="border-b text-xs font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
								<th class="py-2 pr-3">Aktor</th>
								<th class="py-2 pr-3">Aksi</th>
								<th class="py-2 pr-3">Hasil</th>
								<th class="py-2">Waktu</th>
							</tr>
						</thead>
						<tbody>
							{#each data.recent_audits as a (a.id)}
								<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
									<td class="py-2 pr-3 text-xs">{a.actor_username ?? 'system'}</td>
									<td class="py-2 pr-3 font-medium text-xs">{a.action}</td>
									<td class="py-2 pr-3 text-xs capitalize">{a.result}</td>
									<td class="py-2 text-xs tabular-nums" style="color: var(--color-text-secondary);">{formatDateTime(a.created_at)}</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</section>
	{/if}
</div>
