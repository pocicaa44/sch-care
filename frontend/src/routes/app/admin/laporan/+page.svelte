<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { apiFetch, buildQuery } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { formatDate } from '$lib/format';
	import type { AdminReportListItem, CatalogResponse, PaginatedResponse } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let data = $state<PaginatedResponse<AdminReportListItem>>({
		items: [],
		total: 0,
		page: 1,
		per_page: 15,
		total_pages: 1
	});
	let catalog = $state<CatalogResponse>({ categories: [], locations: [] });

	let q = $state('');
	let status = $state('');
	let priority = $state('');
	let categoryId = $state('');
	let locationId = $state('');
	let visibility = $state('');
	let dateFrom = $state('');
	let dateTo = $state('');
	let overdue = $state(false);
	let duplicate = $state('all');
	let sort = $state('priority_sla');
	let filtersOpen = $state(false);
	let currentPage = $state(1);
	let searchTimer: number | undefined;
	const activeFilterCount = $derived(
		[
			status,
			priority,
			categoryId,
			locationId,
			visibility,
			dateFrom,
			dateTo,
			overdue ? '1' : '',
			duplicate !== 'all' ? duplicate : '',
			sort !== 'priority_sla' ? sort : ''
		].filter(Boolean).length
	);

	$effect(() => {
		if (appState.authChecked && appState.user && appState.user.role === 'student') {
			void goto('/app/feed', { replaceState: true });
		}
	});

	async function loadCatalog() {
		try {
			catalog = await apiFetch<CatalogResponse>('/api/v1/catalog');
		} catch {
			// Ignore filter catalog failure.
		}
	}

	async function load(targetPage = 1) {
		loading = true;
		error = '';
		try {
			const qs = buildQuery({
				q: q.trim(),
				status,
				priority,
				category_id: categoryId,
				location_id: locationId,
				visibility,
				date_from: dateFrom,
				date_to: dateTo,
				overdue: overdue ? true : undefined,
				duplicate: duplicate === 'all' ? undefined : duplicate,
				sort,
				page: targetPage,
				per_page: 15
			});
			data = await apiFetch<PaginatedResponse<AdminReportListItem>>(`/api/v1/admin/reports${qs}`);
			currentPage = targetPage;
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memuat antrian laporan.';
		} finally {
			loading = false;
		}
	}

	function scheduleSearch() {
		clearTimeout(searchTimer);
		searchTimer = window.setTimeout(() => void load(1), 350);
	}

	function resetFilters() {
		q = '';
		status = '';
		priority = '';
		categoryId = '';
		locationId = '';
		visibility = '';
		dateFrom = '';
		dateTo = '';
		overdue = false;
		duplicate = 'all';
		sort = 'priority_sla';
		void load(1);
	}

	$effect(() => {
		if (appState.user && appState.user.role !== 'student') {
			if (page.url.searchParams.get('overdue') === 'true') {
				overdue = true;
			}
			void loadCatalog();
			void load(1);
		}
	});
</script>

<svelte:head>
	<title>Antrian Laporan Admin | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-5">
	<div>
		<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">
			Antrian Laporan
		</h1>
		<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
			Mencakup seluruh laporan Publik, Private, sensitif, dan duplikat. Secara default diurutkan dari prioritas Darurat dan SLA terdekat.
		</p>
	</div>

	<section class="card p-4" aria-label="Pencarian dan filter antrian laporan">
		<div class="flex items-center gap-2">
			<div class="relative min-w-0 flex-1">
				<label for="adm-q" class="sr-only">Cari laporan</label>
				<span class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2" style="color: var(--color-text-secondary);">
					<Icon name="search" size={16} />
				</span>
				<input id="adm-q" type="search" bind:value={q} oninput={scheduleSearch} placeholder="Judul, deskripsi, nama, atau username..." class="field-input pl-9" />
			</div>
			<button
				type="button"
				onclick={() => (filtersOpen = !filtersOpen)}
				aria-expanded={filtersOpen}
				aria-controls="adm-filters-panel"
				aria-label={filtersOpen ? 'Sembunyikan filter pencarian' : 'Tampilkan filter pencarian'}
				title={filtersOpen ? 'Sembunyikan filter' : 'Filter'}
				class="btn-outline relative shrink-0 !px-3"
				style={filtersOpen || activeFilterCount > 0
					? 'border-color: var(--color-primary); background-color: var(--color-primary-soft); color: var(--color-primary-ink);'
					: ''}
			>
				<Icon name="filter" size={18} />
				{#if activeFilterCount > 0}
					<span
						class="inline-flex min-w-[18px] items-center justify-center rounded px-1 text-[11px] font-semibold leading-[18px] tabular-nums"
						style="background-color: var(--color-primary); color: var(--color-on-primary);"
					>
						{activeFilterCount}
					</span>
				{/if}
			</button>
		</div>

		{#if filtersOpen}
			<div id="adm-filters-panel" class="mt-3 space-y-3 border-t pt-3" style="border-color: var(--color-border);">
				<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
					<div>
						<label for="adm-status" class="field-label">Status</label>
						<select id="adm-status" bind:value={status} onchange={() => load(1)} class="field-input">
							<option value="">Semua</option>
							<option value="menunggu">Menunggu</option>
							<option value="ditinjau">Ditinjau</option>
							<option value="diproses">Diproses</option>
							<option value="selesai">Selesai</option>
							<option value="ditolak">Ditolak</option>
						</select>
					</div>
					<div>
						<label for="adm-priority" class="field-label">Prioritas</label>
						<select id="adm-priority" bind:value={priority} onchange={() => load(1)} class="field-input">
							<option value="">Semua</option>
							<option value="darurat">Darurat</option>
							<option value="tinggi">Tinggi</option>
							<option value="sedang">Sedang</option>
							<option value="rendah">Rendah</option>
						</select>
					</div>
					<div>
						<label for="adm-cat" class="field-label">Kategori</label>
						<select id="adm-cat" bind:value={categoryId} onchange={() => load(1)} class="field-input">
							<option value="">Semua</option>
							{#each catalog.categories as c (c.id)}
								<option value={c.id}>{c.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="adm-sort" class="field-label">Urutkan</label>
						<select id="adm-sort" bind:value={sort} onchange={() => load(1)} class="field-input">
							<option value="priority_sla">Prioritas &amp; SLA</option>
							<option value="sla_asc">Tenggat SLA terdekat</option>
							<option value="newest">Terbaru</option>
							<option value="oldest">Terlama</option>
						</select>
					</div>
				</div>

				<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
					<div>
						<label for="adm-loc" class="field-label">Lokasi</label>
						<select id="adm-loc" bind:value={locationId} onchange={() => load(1)} class="field-input">
							<option value="">Semua</option>
							{#each catalog.locations as l (l.id)}
								<option value={l.id}>{l.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="adm-vis" class="field-label">Visibilitas</label>
						<select id="adm-vis" bind:value={visibility} onchange={() => load(1)} class="field-input">
							<option value="">Semua</option>
							<option value="public">Publik</option>
							<option value="private">Private</option>
						</select>
					</div>
					<div>
						<label for="adm-dup" class="field-label">Duplikat</label>
						<select id="adm-dup" bind:value={duplicate} onchange={() => load(1)} class="field-input">
							<option value="all">Semua</option>
							<option value="exclude">Bukan duplikat</option>
							<option value="only">Hanya duplikat</option>
						</select>
					</div>
					<div>
						<label for="adm-from" class="field-label">Dari Tanggal</label>
						<input id="adm-from" type="date" bind:value={dateFrom} onchange={() => load(1)} class="field-input" />
					</div>
				</div>

				<div class="flex flex-wrap items-center justify-between gap-2">
					<div class="flex flex-wrap items-center gap-4">
						<label class="inline-flex min-h-[44px] items-center gap-2 text-sm" style="color: var(--color-text-primary);">
							<input type="checkbox" bind:checked={overdue} onchange={() => load(1)} class="h-4 w-4" />
							<span>Hanya laporan overdue</span>
						</label>
						<div class="flex items-center gap-2">
							<label for="adm-to" class="text-xs" style="color: var(--color-text-secondary);">Sampai:</label>
							<input id="adm-to" type="date" bind:value={dateTo} onchange={() => load(1)} class="field-input !min-h-[38px] !w-auto text-xs" />
						</div>
					</div>
					<button type="button" class="btn-ghost text-xs" onclick={resetFilters}>Reset filter</button>
				</div>
			</div>
		{/if}
	</section>

	{#if loading}
		<StateView mode="loading" title="Memuat antrian laporan..." rows={6} />
	{:else if error}
		<StateView mode="error" description={error} onAction={() => load(currentPage)} />
	{:else if data.items.length === 0}
		<StateView
			mode="empty"
			title="Tidak ada laporan yang sesuai"
			description="Coba reset filter untuk melihat seluruh laporan."
			actionLabel="Reset filter"
			onAction={resetFilters}
		/>
	{:else}
		<div class="card overflow-x-auto">
			<table class="w-full min-w-[820px] border-collapse text-left text-sm">
				<thead>
					<tr class="border-b text-xs font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
						<th class="px-4 py-3">Laporan</th>
						<th class="px-4 py-3">Pelapor</th>
						<th class="px-4 py-3">Status</th>
						<th class="px-4 py-3">Prioritas</th>
						<th class="px-4 py-3">SLA</th>
						<th class="px-4 py-3">Dibuat</th>
						<th class="px-4 py-3 text-right">Tindakan</th>
					</tr>
				</thead>
				<tbody>
					{#each data.items as item (item.id)}
						<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
							<td class="px-4 py-3">
								<div class="flex flex-wrap items-center gap-1.5">
									<a href="/app/laporan/{item.id}" class="font-medium hover:underline" style="color: var(--color-text-primary);">
										{item.title}
									</a>
									{#if !item.is_read_by_admin}
										<span class="rounded px-1.5 py-0.5 text-[11px] font-semibold text-white" style="background-color: var(--color-danger-solid);">Baru</span>
									{/if}
									{#if item.category_is_sensitive}<StatusBadge kind="sensitive" />{/if}
									{#if item.is_duplicate}<StatusBadge kind="duplicate" />{/if}
									{#if item.is_deleted_by_student}
										<span class="rounded px-1.5 py-0.5 text-[11px]" style="background-color: var(--color-surface-elevated); color: var(--color-text-secondary);">Dihapus siswa</span>
									{/if}
								</div>
								<p class="mt-0.5 text-xs" style="color: var(--color-text-secondary);">
									{item.category_name} · {item.location_name} · {item.visibility === 'private' ? 'Private' : 'Publik'}
								</p>
							</td>
							<td class="px-4 py-3 text-xs">
								<span class="block font-medium" style="color: var(--color-text-primary);">{item.reporter_name}</span>
								<span style="color: var(--color-text-secondary);">@{item.reporter_username}{item.reporter_is_active ? '' : ' (Nonaktif)'}</span>
							</td>
							<td class="px-4 py-3"><StatusBadge kind="status" value={item.status} /></td>
							<td class="px-4 py-3"><StatusBadge kind="priority" value={item.priority} /></td>
							<td class="px-4 py-3"><StatusBadge kind="sla" sla={item.sla} /></td>
							<td class="px-4 py-3 text-xs tabular-nums" style="color: var(--color-text-secondary);">{formatDate(item.created_at)}</td>
							<td class="px-4 py-3 text-right">
								<a href="/app/laporan/{item.id}" class="btn-outline !min-h-[36px] !px-3 text-xs">Buka</a>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<Pagination page={data.page} totalPages={data.total_pages} total={data.total} onPage={load} />
	{/if}
</div>
