<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch, buildQuery } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import { fieldLabel, formatDateTime, roleLabel } from '$lib/format';
	import type { AuditLogItem, FullChangeHistoryItem, PaginatedResponse } from '$lib/types';

	let tab = $state<'audit' | 'changes'>('audit');
	let loading = $state(true);
	let error = $state('');
	let q = $state('');
	let resultFilter = $state('');
	let filtersOpen = $state(false);

	let audits = $state<PaginatedResponse<AuditLogItem>>({ items: [], total: 0, page: 1, per_page: 25, total_pages: 1 });
	let changes = $state<PaginatedResponse<FullChangeHistoryItem>>({ items: [], total: 0, page: 1, per_page: 25, total_pages: 1 });

	$effect(() => {
		if (appState.authChecked && appState.user && appState.user.role !== 'superadmin') {
			void goto('/app', { replaceState: true });
		}
	});

	async function loadAudits(p = 1) {
		loading = true;
		error = '';
		try {
			audits = await apiFetch<PaginatedResponse<AuditLogItem>>(
				`/api/v1/superadmin/audit-logs${buildQuery({ q: q.trim(), result: resultFilter, page: p, per_page: 25 })}`
			);
		} catch (err: unknown) {
			error = (err as { message?: string })?.message ?? 'Gagal memuat audit log.';
		} finally {
			loading = false;
		}
	}

	async function loadChanges(p = 1) {
		loading = true;
		error = '';
		try {
			changes = await apiFetch<PaginatedResponse<FullChangeHistoryItem>>(
				`/api/v1/superadmin/change-history${buildQuery({ page: p, per_page: 25 })}`
			);
		} catch (err: unknown) {
			error = (err as { message?: string })?.message ?? 'Gagal memuat riwayat perubahan.';
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (appState.user?.role === 'superadmin') {
			if (tab === 'audit') void loadAudits(1);
			else void loadChanges(1);
		}
	});
</script>

<svelte:head>
	<title>Audit Log &amp; Change History | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-5">
	<div>
		<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">Audit Log &amp; Change History</h1>
		<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
			Seluruh catatan bersifat append-only (dilindungi trigger PostgreSQL) dan tidak dapat diubah atau dihapus.
		</p>
	</div>

	<div class="flex flex-wrap gap-2" role="tablist" aria-label="Pilih jenis catatan">
		<button type="button" role="tab" aria-selected={tab === 'audit'} class={tab === 'audit' ? 'btn-primary' : 'btn-outline'} onclick={() => (tab = 'audit')}>
			Audit Log Sistem
		</button>
		<button type="button" role="tab" aria-selected={tab === 'changes'} class={tab === 'changes' ? 'btn-primary' : 'btn-outline'} onclick={() => (tab = 'changes')}>
			Change History Laporan
		</button>
	</div>

	{#if tab === 'audit'}
		<div class="card p-4">
			<div class="flex items-center gap-2">
				<div class="relative min-w-0 flex-1">
					<label for="au-q" class="sr-only">Cari audit log</label>
					<span class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2" style="color: var(--color-text-secondary);">
						<Icon name="search" size={16} />
					</span>
					<input id="au-q" type="search" bind:value={q} onkeydown={(e) => e.key === 'Enter' && loadAudits(1)} placeholder="Username, aksi, atau ID objek..." class="field-input pl-9" />
				</div>
				<button
					type="button"
					onclick={() => (filtersOpen = !filtersOpen)}
					aria-expanded={filtersOpen}
					aria-controls="au-filters-panel"
					aria-label={filtersOpen ? 'Sembunyikan filter audit' : 'Tampilkan filter audit'}
					title={filtersOpen ? 'Sembunyikan filter' : 'Filter'}
					class="btn-outline shrink-0 !px-3"
					style={filtersOpen || resultFilter
						? 'border-color: var(--color-primary); background-color: var(--color-primary-soft); color: var(--color-primary-ink);'
						: ''}
				>
					<Icon name="filter" size={18} />
					{#if resultFilter}
						<span
							class="inline-flex min-w-[18px] items-center justify-center rounded px-1 text-[11px] font-semibold leading-[18px] tabular-nums"
							style="background-color: var(--color-primary); color: var(--color-on-primary);"
						>
							1
						</span>
					{/if}
				</button>
				<button type="button" class="btn-outline shrink-0" onclick={() => loadAudits(1)}>Cari</button>
			</div>
			{#if filtersOpen}
				<div id="au-filters-panel" class="mt-3 flex flex-wrap items-end gap-3 border-t pt-3" style="border-color: var(--color-border);">
					<div class="w-44">
						<label for="au-res" class="field-label">Hasil</label>
						<select id="au-res" bind:value={resultFilter} onchange={() => loadAudits(1)} class="field-input">
							<option value="">Semua</option>
							<option value="success">Success</option>
							<option value="failure">Failure</option>
							<option value="denied">Denied</option>
						</select>
					</div>
				</div>
			{/if}
		</div>

		{#if loading}
			<StateView mode="loading" title="Memuat audit log..." rows={6} />
		{:else if error}
			<StateView mode="error" description={error} onAction={() => loadAudits(audits.page)} />
		{:else if audits.items.length === 0}
			<StateView mode="empty" title="Belum ada catatan audit" />
		{:else}
			<div class="card overflow-x-auto">
				<table class="w-full min-w-[760px] border-collapse text-left text-xs">
					<thead>
						<tr class="border-b font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
							<th class="px-4 py-3">Waktu</th>
							<th class="px-4 py-3">Aktor</th>
							<th class="px-4 py-3">Aksi</th>
							<th class="px-4 py-3">Objek</th>
							<th class="px-4 py-3">Hasil</th>
							<th class="px-4 py-3">IP</th>
						</tr>
					</thead>
					<tbody>
						{#each audits.items as a (a.id)}
							<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
								<td class="px-4 py-2.5 tabular-nums whitespace-nowrap">{formatDateTime(a.created_at)}</td>
								<td class="px-4 py-2.5">{a.actor_username ?? 'system'} ({roleLabel(a.actor_role ?? 'system')})</td>
								<td class="px-4 py-2.5 font-medium">{a.action}</td>
								<td class="px-4 py-2.5">{a.target_type}{a.target_id ? ` · ${a.target_id.slice(0, 8)}` : ''}</td>
								<td class="px-4 py-2.5 capitalize">{a.result}</td>
								<td class="px-4 py-2.5 tabular-nums">{a.ip_address ?? '-'}</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pagination page={audits.page} totalPages={audits.total_pages} total={audits.total} onPage={loadAudits} />
		{/if}
	{:else}
		{#if loading}
			<StateView mode="loading" title="Memuat riwayat perubahan..." rows={6} />
		{:else if error}
			<StateView mode="error" description={error} onAction={() => loadChanges(changes.page)} />
		{:else if changes.items.length === 0}
			<StateView mode="empty" title="Belum ada perubahan laporan" />
		{:else}
			<div class="card overflow-x-auto">
				<table class="w-full min-w-[780px] border-collapse text-left text-xs">
					<thead>
						<tr class="border-b font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
							<th class="px-4 py-3">Waktu</th>
							<th class="px-4 py-3">Laporan</th>
							<th class="px-4 py-3">Field</th>
							<th class="px-4 py-3">Sebelum</th>
							<th class="px-4 py-3">Sesudah</th>
							<th class="px-4 py-3">Aktor</th>
						</tr>
					</thead>
					<tbody>
						{#each changes.items as ch (ch.id)}
							<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
								<td class="px-4 py-2.5 tabular-nums whitespace-nowrap">{formatDateTime(ch.created_at)}</td>
								<td class="px-4 py-2.5">
									<a href="/app/laporan/{ch.report_id}" class="font-medium hover:underline" style="color: var(--color-primary);">
										{ch.report_title}
									</a>
								</td>
								<td class="px-4 py-2.5">{fieldLabel(ch.field_name)}</td>
								<td class="px-4 py-2.5 max-w-[180px] truncate">{ch.before_value === null ? '-' : JSON.stringify(ch.before_value)}</td>
								<td class="px-4 py-2.5 max-w-[180px] truncate">{ch.after_value === null ? '-' : JSON.stringify(ch.after_value)}</td>
								<td class="px-4 py-2.5">{ch.actor_username ?? 'system'} ({roleLabel(ch.actor_role)})</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pagination page={changes.page} totalPages={changes.total_pages} total={changes.total} onPage={loadChanges} />
		{/if}
	{/if}
</div>
