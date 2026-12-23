<script lang="ts">
	import { apiFetch, attachmentUrl, buildQuery } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { formatDate } from '$lib/format';
	import type { CatalogResponse, PaginatedResponse, PublicReportItem } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let data = $state<PaginatedResponse<PublicReportItem>>({
		items: [],
		total: 0,
		page: 1,
		per_page: 12,
		total_pages: 1
	});
	let catalog = $state<CatalogResponse>({ categories: [], locations: [] });

	let search = $state('');
	let status = $state('');
	let categoryId = $state('');
	let locationId = $state('');
	let priority = $state('');
	let sort = $state('newest');
	let overdueOnly = $state(false);
	let filtersOpen = $state(false);
	let currentPage = $state(1);

	let searchTimer: number | undefined;

	async function loadCatalog() {
		try {
			catalog = await apiFetch<CatalogResponse>('/api/v1/catalog');
		} catch {
			// Catalog filter options gracefully stay empty if unavailable.
		}
	}

	async function loadFeed(targetPage = 1) {
		loading = true;
		error = '';
		try {
			const qs = buildQuery({
				q: search.trim(),
				status,
				category_id: categoryId,
				location_id: locationId,
				priority,
				sort,
				overdue: overdueOnly ? true : undefined,
				page: targetPage,
				per_page: 12
			});
			data = await apiFetch<PaginatedResponse<PublicReportItem>>(`/api/v1/reports/feed${qs}`);
			currentPage = targetPage;
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memuat feed laporan publik.';
		} finally {
			loading = false;
		}
	}

	function scheduleSearch() {
		clearTimeout(searchTimer);
		searchTimer = window.setTimeout(() => void loadFeed(1), 350);
	}

	function resetFilters() {
		search = '';
		status = '';
		categoryId = '';
		locationId = '';
		priority = '';
		sort = 'newest';
		overdueOnly = false;
		void loadFeed(1);
	}

	$effect(() => {
		void loadCatalog();
		void loadFeed(1);
	});

	const activeFilterCount = $derived(
		[status, categoryId, locationId, priority, overdueOnly ? '1' : '', sort !== 'newest' ? sort : ''].filter(Boolean).length
	);
	const hasFilters = $derived(Boolean(search.trim() || activeFilterCount > 0));
</script>

<svelte:head>
	<title>Feed Laporan Publik | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-5">
	<div class="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">
				Feed Laporan Publik
			</h1>
			<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
				Pantau masalah sekolah yang sudah dilaporkan. Identitas pelapor dan percakapan internal selalu dirahasiakan.
			</p>
		</div>
		{#if appState.user?.role === 'student'}
			<a href="/app/laporan/baru" class="btn-primary shrink-0">
				<Icon name="plus" size={16} />
				<span>Buat Laporan</span>
			</a>
		{/if}
	</div>

	<section class="card p-4" aria-label="Pencarian dan filter laporan publik">
		<div class="flex items-center gap-2">
			<div class="relative min-w-0 flex-1">
				<label for="feed-q" class="sr-only">Cari laporan</label>
				<span class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2" style="color: var(--color-text-secondary);">
					<Icon name="search" size={16} />
				</span>
				<input
					id="feed-q"
					type="search"
					bind:value={search}
					oninput={scheduleSearch}
					placeholder="Cari judul atau deskripsi..."
					class="field-input pl-9"
				/>
			</div>
			<button
				type="button"
				onclick={() => (filtersOpen = !filtersOpen)}
				aria-expanded={filtersOpen}
				aria-controls="feed-filters-panel"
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
			<div id="feed-filters-panel" class="mt-3 border-t pt-3" style="border-color: var(--color-border);">
				<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
					<div>
						<label for="feed-status" class="field-label">Status</label>
						<select id="feed-status" bind:value={status} onchange={() => loadFeed(1)} class="field-input">
							<option value="">Semua status</option>
							<option value="menunggu">Menunggu</option>
							<option value="ditinjau">Ditinjau</option>
							<option value="diproses">Diproses</option>
							<option value="selesai">Selesai</option>
							<option value="ditolak">Ditolak</option>
						</select>
					</div>
					<div>
						<label for="feed-cat" class="field-label">Kategori</label>
						<select id="feed-cat" bind:value={categoryId} onchange={() => loadFeed(1)} class="field-input">
							<option value="">Semua kategori</option>
							{#each catalog.categories.filter((c) => !c.is_sensitive) as c (c.id)}
								<option value={c.id}>{c.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="feed-loc" class="field-label">Lokasi</label>
						<select id="feed-loc" bind:value={locationId} onchange={() => loadFeed(1)} class="field-input">
							<option value="">Semua lokasi</option>
							{#each catalog.locations as l (l.id)}
								<option value={l.id}>{l.name}</option>
							{/each}
						</select>
					</div>
					<div>
						<label for="feed-sort" class="field-label">Urutkan</label>
						<select id="feed-sort" bind:value={sort} onchange={() => loadFeed(1)} class="field-input">
							<option value="newest">Terbaru</option>
							<option value="oldest">Terlama</option>
							<option value="priority_sla">Prioritas &amp; SLA</option>
							<option value="sla_asc">Tenggat SLA terdekat</option>
						</select>
					</div>
				</div>
				<div class="mt-3 flex flex-wrap items-center justify-between gap-2">
					<div class="flex flex-wrap items-center gap-4">
						<label class="inline-flex min-h-[44px] items-center gap-2 text-sm" style="color: var(--color-text-primary);">
							<input type="checkbox" bind:checked={overdueOnly} onchange={() => loadFeed(1)} class="h-4 w-4" />
							<span>Hanya laporan overdue</span>
						</label>
						<div class="flex items-center gap-2">
							<label for="feed-prio" class="text-xs font-medium" style="color: var(--color-text-secondary);">Prioritas:</label>
							<select id="feed-prio" bind:value={priority} onchange={() => loadFeed(1)} class="field-input !min-h-[38px] !w-auto !py-1.5 text-sm">
								<option value="">Semua</option>
								<option value="darurat">Darurat</option>
								<option value="tinggi">Tinggi</option>
								<option value="sedang">Sedang</option>
								<option value="rendah">Rendah</option>
							</select>
						</div>
					</div>
					{#if hasFilters}
						<button type="button" class="btn-ghost text-xs" onclick={resetFilters}>Reset filter</button>
					{/if}
				</div>
			</div>
		{/if}
	</section>

	{#if loading}
		<StateView mode="loading" title="Memuat feed laporan publik..." rows={5} />
	{:else if error}
		<StateView mode="error" description={error} onAction={() => loadFeed(currentPage)} />
	{:else if data.items.length === 0}
		<StateView
			mode="empty"
			title={hasFilters ? 'Tidak ada laporan yang sesuai filter' : 'Belum ada laporan publik'}
			description={hasFilters
				? 'Coba ubah kata kunci atau reset filter untuk melihat laporan lain.'
				: 'Laporan publik yang dikirim warga sekolah akan tampil di halaman ini tanpa identitas pelapor.'}
			actionLabel={hasFilters ? 'Reset filter' : appState.user?.role === 'student' ? 'Buat Laporan' : undefined}
			actionHref={!hasFilters && appState.user?.role === 'student' ? '/app/laporan/baru' : undefined}
			onAction={hasFilters ? resetFilters : undefined}
		/>
	{:else}
		<div class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
			{#each data.items as item (item.id)}
				<article class="card flex flex-col overflow-hidden">
					{#if item.thumb_attachment_id}
						<a href="/app/laporan/{item.id}" class="block aspect-[16/9] w-full overflow-hidden border-b" style="border-color: var(--color-border); background-color: var(--color-surface-elevated);">
							<img
								src={attachmentUrl(item.thumb_attachment_id, 'thumb')}
								alt="Foto awal laporan: {item.title}"
								width="320"
								height="180"
								loading="lazy"
								class="h-full w-full object-cover"
							/>
						</a>
					{/if}
					<div class="flex flex-1 flex-col p-4">
						<div class="flex flex-wrap items-center gap-1.5">
							<StatusBadge kind="status" value={item.status} />
							<StatusBadge kind="priority" value={item.priority} />
						</div>
						<h2 class="mt-3 text-[15px] font-semibold leading-snug" style="color: var(--color-text-primary);">
							<a href="/app/laporan/{item.id}" class="hover:underline">{item.title}</a>
						</h2>
						<p class="mt-1.5 line-clamp-2 text-sm" style="color: var(--color-text-secondary);">
							{item.description_preview}
						</p>
						<dl class="mt-4 flex flex-wrap gap-x-4 gap-y-1 border-t pt-3 text-xs" style="border-color: var(--color-border); color: var(--color-text-secondary);">
							<div><dt class="sr-only">Kategori</dt><dd>{item.category_name}</dd></div>
							<div><dt class="sr-only">Lokasi</dt><dd>{item.location_name}</dd></div>
							<div class="ml-auto"><dt class="sr-only">Tanggal dibuat</dt><dd class="tabular-nums">{formatDate(item.created_at)}</dd></div>
						</dl>
						<div class="mt-3 flex items-center justify-between gap-2">
							<StatusBadge kind="sla" sla={item.sla} />
							<a href="/app/laporan/{item.id}" class="text-xs font-semibold hover:underline" style="color: var(--color-primary);">
								Lihat Detail
							</a>
						</div>
					</div>
				</article>
			{/each}
		</div>
		<Pagination page={data.page} totalPages={data.total_pages} total={data.total} onPage={loadFeed} />
	{/if}
</div>
