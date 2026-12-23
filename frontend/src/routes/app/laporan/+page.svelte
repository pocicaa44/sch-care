<script lang="ts">
	import { apiFetch, buildQuery } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { formatDate } from '$lib/format';
	import type { PaginatedResponse, PublicReportItem } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let data = $state<PaginatedResponse<PublicReportItem>>({
		items: [],
		total: 0,
		page: 1,
		per_page: 12,
		total_pages: 1
	});

	let search = $state('');
	let status = $state('');
	let sort = $state('newest');
	let filtersOpen = $state(false);
	let currentPage = $state(1);
	let searchTimer: number | undefined;
	const activeFilterCount = $derived([status, sort !== 'newest' ? sort : ''].filter(Boolean).length);

	async function loadMine(targetPage = 1) {
		loading = true;
		error = '';
		try {
			const qs = buildQuery({ q: search.trim(), status, sort, page: targetPage, per_page: 12 });
			data = await apiFetch<PaginatedResponse<PublicReportItem>>(`/api/v1/reports/mine${qs}`);
			currentPage = targetPage;
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memuat daftar laporan Anda.';
		} finally {
			loading = false;
		}
	}

	function scheduleSearch() {
		clearTimeout(searchTimer);
		searchTimer = window.setTimeout(() => void loadMine(1), 350);
	}

	$effect(() => {
		void loadMine(1);
	});
</script>

<svelte:head>
	<title>Laporan Saya | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-5">
	<div class="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">
				Laporan Saya
			</h1>
			<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
				Pantau status, balasan admin, tenggat konfirmasi penyelesaian, dan laporan Private milik Anda.
			</p>
		</div>
		<a href="/app/laporan/baru" class="btn-primary shrink-0">
			<Icon name="plus" size={16} />
			<span>Buat Laporan</span>
		</a>
	</div>

	<section class="card p-4" aria-label="Pencarian dan filter laporan saya">
		<div class="flex items-center gap-2">
			<div class="relative min-w-0 flex-1">
				<label for="mine-q" class="sr-only">Cari laporan</label>
				<span class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2" style="color: var(--color-text-secondary);">
					<Icon name="search" size={16} />
				</span>
				<input id="mine-q" type="search" bind:value={search} oninput={scheduleSearch} placeholder="Cari judul atau deskripsi..." class="field-input pl-9" />
			</div>
			<button
				type="button"
				onclick={() => (filtersOpen = !filtersOpen)}
				aria-expanded={filtersOpen}
				aria-controls="mine-filters-panel"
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
			<div id="mine-filters-panel" class="mt-3 grid grid-cols-1 gap-3 border-t pt-3 sm:grid-cols-2" style="border-color: var(--color-border);">
				<div>
					<label for="mine-status" class="field-label">Status</label>
					<select id="mine-status" bind:value={status} onchange={() => loadMine(1)} class="field-input">
						<option value="">Semua status</option>
						<option value="menunggu">Menunggu</option>
						<option value="ditinjau">Ditinjau</option>
						<option value="diproses">Diproses</option>
						<option value="selesai">Selesai</option>
						<option value="ditolak">Ditolak</option>
					</select>
				</div>
				<div>
					<label for="mine-sort" class="field-label">Urutkan</label>
					<select id="mine-sort" bind:value={sort} onchange={() => loadMine(1)} class="field-input">
						<option value="newest">Terbaru</option>
						<option value="oldest">Terlama</option>
						<option value="priority_sla">Prioritas &amp; SLA</option>
					</select>
				</div>
			</div>
		{/if}
	</section>

	{#if loading}
		<StateView mode="loading" title="Memuat laporan Anda..." rows={5} />
	{:else if error}
		<StateView mode="error" description={error} onAction={() => loadMine(currentPage)} />
	{:else if data.items.length === 0}
		<StateView
			mode="empty"
			title={search || status ? 'Tidak ada laporan yang cocok' : 'Belum ada laporan yang Anda kirim'}
			description={search || status
				? 'Ubah filter pencarian untuk menampilkan laporan lainnya.'
				: 'Laporkan kerusakan fasilitas atau kondisi sekolah agar segera ditinjau admin.'}
			actionLabel="Buat Laporan"
			actionHref="/app/laporan/baru"
		/>
	{:else}
		<div class="card overflow-x-auto">
			<table class="w-full min-w-[680px] border-collapse text-left text-sm">
				<thead>
					<tr class="border-b text-xs font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
						<th class="px-4 py-3">Laporan</th>
						<th class="px-4 py-3">Visibilitas</th>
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
								<a href="/app/laporan/{item.id}" class="font-medium hover:underline" style="color: var(--color-text-primary);">
									{item.title}
								</a>
								<p class="mt-0.5 text-xs" style="color: var(--color-text-secondary);">
									{item.category_name} · {item.location_name}
								</p>
							</td>
							<td class="px-4 py-3"><StatusBadge kind="visibility" value={item.visibility} /></td>
							<td class="px-4 py-3"><StatusBadge kind="status" value={item.status} /></td>
							<td class="px-4 py-3"><StatusBadge kind="priority" value={item.priority} /></td>
							<td class="px-4 py-3"><StatusBadge kind="sla" sla={item.sla} /></td>
							<td class="px-4 py-3 text-xs tabular-nums" style="color: var(--color-text-secondary);">{formatDate(item.created_at)}</td>
							<td class="px-4 py-3 text-right">
								<a href="/app/laporan/{item.id}" class="btn-outline !min-h-[36px] !px-3 text-xs">Detail</a>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<Pagination page={data.page} totalPages={data.total_pages} total={data.total} onPage={loadMine} />
	{/if}
</div>
