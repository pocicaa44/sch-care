<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import TrendChart from '$lib/components/TrendChart.svelte';
	import { formatDateTime } from '$lib/format';
	import type { AdminStatsResponse } from '$lib/types';

	let period = $state<'daily' | 'weekly' | 'monthly'>('monthly');
	let loading = $state(true);
	let error = $state('');
	let stats = $state<AdminStatsResponse | null>(null);

	$effect(() => {
		if (appState.authChecked && appState.user && appState.user.role === 'student') {
			void goto('/app/feed', { replaceState: true });
		}
	});

	async function load(p: 'daily' | 'weekly' | 'monthly' = period) {
		loading = true;
		error = '';
		try {
			stats = await apiFetch<AdminStatsResponse>(`/api/v1/admin/stats?period=${p}`);
			period = p;
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memuat statistik operasional.';
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		if (appState.user && appState.user.role !== 'student') {
			void load(period);
		}
	});
</script>

<svelte:head>
	<title>Dashboard Admin | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-6">
	<div class="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">
				Dashboard Operasional
			</h1>
			<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
				Pantau laporan Darurat, tenggat SLA, dan distribusi penanganan fasilitas sekolah.
			</p>
		</div>
		<a href="/app/admin/laporan" class="btn-primary shrink-0">Buka Antrian Laporan</a>
	</div>

	{#if loading && !stats}
		<StateView mode="loading" title="Memuat statistik operasional..." rows={6} />
	{:else if error}
		<StateView mode="error" description={error} onAction={() => load(period)} />
	{:else if stats}
		<!-- Priority operational counts (Darurat & SLA watch first) -->
		<section aria-label="Ringkasan operasional">
			<div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
				<div class="card p-4">
					<p class="text-xs font-medium" style="color: var(--color-text-secondary);">Darurat Aktif</p>
					<p class="mt-1 text-2xl font-bold tabular-nums" style="color: {stats.emergency_open > 0 ? 'var(--color-danger-ink)' : 'var(--color-text-primary)'};">
						{stats.emergency_open}
					</p>
				</div>
				<div class="card p-4">
					<p class="text-xs font-medium" style="color: var(--color-text-secondary);">Overdue</p>
					<p class="mt-1 text-2xl font-bold tabular-nums" style="color: {stats.overdue_open > 0 ? 'var(--color-danger-ink)' : 'var(--color-text-primary)'};">
						{stats.overdue_open}
					</p>
				</div>
				<div class="card p-4">
					<p class="text-xs font-medium" style="color: var(--color-text-secondary);">Mendekati SLA (24j)</p>
					<p class="mt-1 text-2xl font-bold tabular-nums" style="color: {stats.near_due_open > 0 ? 'var(--color-warning-ink)' : 'var(--color-text-primary)'};">
						{stats.near_due_open}
					</p>
				</div>
				<div class="card p-4">
					<p class="text-xs font-medium" style="color: var(--color-text-secondary);">Kepatuhan SLA</p>
					<p class="mt-1 text-2xl font-bold tabular-nums" style="color: var(--color-text-primary);">
						{stats.sla_compliance_pct}%
					</p>
				</div>
			</div>

			<div class="mt-3 grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
				<div class="card p-3.5">
					<p class="text-xs" style="color: var(--color-text-secondary);">Total Laporan</p>
					<p class="mt-0.5 text-lg font-bold tabular-nums">{stats.total_reports}</p>
				</div>
				<div class="card p-3.5">
					<p class="text-xs" style="color: var(--color-text-secondary);">Menunggu</p>
					<p class="mt-0.5 text-lg font-bold tabular-nums">{stats.waiting}</p>
				</div>
				<div class="card p-3.5">
					<p class="text-xs" style="color: var(--color-text-secondary);">Ditinjau</p>
					<p class="mt-0.5 text-lg font-bold tabular-nums">{stats.reviewed}</p>
				</div>
				<div class="card p-3.5">
					<p class="text-xs" style="color: var(--color-text-secondary);">Diproses</p>
					<p class="mt-0.5 text-lg font-bold tabular-nums">{stats.in_progress}</p>
				</div>
				<div class="card p-3.5">
					<p class="text-xs" style="color: var(--color-text-secondary);">Selesai</p>
					<p class="mt-0.5 text-lg font-bold tabular-nums">{stats.resolved}</p>
				</div>
				<div class="card p-3.5">
					<p class="text-xs" style="color: var(--color-text-secondary);">Ditolak</p>
					<p class="mt-0.5 text-lg font-bold tabular-nums">{stats.rejected}</p>
				</div>
			</div>
			<p class="mt-2 text-xs" style="color: var(--color-text-secondary);">
				{stats.definition_note} Duplikat: <span class="tabular-nums">{stats.duplicate_reports}</span>, soft-deleted siswa: <span class="tabular-nums">{stats.soft_deleted_reports}</span>, penyelesaian: <span class="tabular-nums">{stats.completion_rate_pct}%</span>.
			</p>
		</section>

		<!-- Actionable watchlist: Darurat & Overdue -->
		<section class="card p-5">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">
					Laporan Darurat dan Mendekati / Melewati SLA
				</h2>
				<a href="/app/admin/laporan?overdue=true" class="text-xs font-semibold hover:underline" style="color: var(--color-primary);">
					Lihat semua overdue
				</a>
			</div>
			{#if stats.urgent_and_overdue.length === 0}
				<p class="mt-3 text-sm" style="color: var(--color-text-secondary);">
					Tidak ada laporan Darurat atau overdue aktif saat ini.
				</p>
			{:else}
				<div class="mt-3 overflow-x-auto">
					<table class="w-full min-w-[640px] border-collapse text-left text-sm">
						<thead>
							<tr class="border-b text-xs font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
								<th class="py-2 pr-4">Laporan</th>
								<th class="py-2 pr-4">Status</th>
								<th class="py-2 pr-4">Prioritas</th>
								<th class="py-2 pr-4">Tenggat SLA</th>
								<th class="py-2 text-right">Aksi</th>
							</tr>
						</thead>
						<tbody>
							{#each stats.urgent_and_overdue as item (item.id)}
								<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
									<td class="py-2.5 pr-4">
										<a href="/app/laporan/{item.id}" class="font-medium hover:underline" style="color: var(--color-text-primary);">
											{item.title}
										</a>
										<span class="block text-xs" style="color: var(--color-text-secondary);">
											{item.category_name} · {item.location_name}
										</span>
									</td>
									<td class="py-2.5 pr-4"><StatusBadge kind="status" value={item.status} /></td>
									<td class="py-2.5 pr-4"><StatusBadge kind="priority" value={item.priority} /></td>
									<td class="py-2.5 pr-4 text-xs tabular-nums" style="color: var(--color-text-secondary);">
										{formatDateTime(item.sla_due_at)}
									</td>
									<td class="py-2.5 text-right">
										<a href="/app/laporan/{item.id}" class="btn-outline !min-h-[36px] !px-3 text-xs">Tangani</a>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		</section>

		<!-- Charts answering explicit operational questions -->
		<div class="grid grid-cols-1 gap-5 lg:grid-cols-2">
			<section class="card p-5">
				<div class="mb-4 flex flex-wrap items-center justify-between gap-2">
					<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">
						Jumlah laporan masuk per periode
					</h2>
					<div class="flex gap-1" role="tablist" aria-label="Pilih periode grafik">
						{#each [['daily', 'Harian'], ['weekly', 'Mingguan'], ['monthly', 'Bulanan']] as [val, label] (val)}
							<button
								type="button"
								role="tab"
								aria-selected={period === val}
								onclick={() => load(val as 'daily' | 'weekly' | 'monthly')}
								class="min-h-[34px] rounded-md px-2.5 text-xs font-medium"
								style="
									background-color: {period === val ? 'var(--color-primary-soft)' : 'transparent'};
									color: {period === val ? 'var(--color-primary-ink)' : 'var(--color-text-secondary)'};
								"
							>
								{label}
							</button>
						{/each}
					</div>
				</div>
				<TrendChart
					kind="line"
					data={stats.trend}
					label="Laporan masuk"
					ariaLabel="Grafik jumlah laporan masuk berdasarkan periode {period}"
				/>
			</section>

			<section class="card p-5">
				<h2 class="mb-4 text-base font-semibold" style="color: var(--color-text-primary);">
					Lokasi dengan laporan terbanyak
				</h2>
				{#if stats.by_location.length === 0}
					<p class="py-12 text-center text-sm" style="color: var(--color-text-secondary);">
						Belum ada data laporan untuk dianalisis per lokasi.
					</p>
				{:else}
					<TrendChart
						kind="bar"
						data={stats.by_location}
						label="Jumlah laporan"
						ariaLabel="Grafik distribusi laporan berdasarkan lokasi sekolah"
					/>
				{/if}
			</section>
		</div>

		<!-- Recent reports -->
		<section class="card p-5">
			<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">Laporan Terbaru</h2>
			{#if stats.recent_reports.length === 0}
				<p class="mt-3 text-sm" style="color: var(--color-text-secondary);">Belum ada laporan yang masuk.</p>
			{:else}
				<ul class="mt-3 divide-y" style="border-color: var(--color-border);">
					{#each stats.recent_reports as item (item.id)}
						<li class="flex flex-wrap items-center justify-between gap-2 py-3">
							<div class="min-w-0">
								<a href="/app/laporan/{item.id}" class="font-medium hover:underline" style="color: var(--color-text-primary);">
									{item.title}
								</a>
								{#if !item.is_read_by_admin}
									<span class="ml-2 rounded px-1.5 py-0.5 text-[11px] font-semibold text-white" style="background-color: var(--color-danger-solid);">Baru</span>
								{/if}
								<p class="text-xs tabular-nums" style="color: var(--color-text-secondary);">
									{item.category_name} · {item.location_name} · {formatDateTime(item.created_at)}
								</p>
							</div>
							<div class="flex items-center gap-1.5">
								<StatusBadge kind="status" value={item.status} />
								<StatusBadge kind="priority" value={item.priority} />
							</div>
						</li>
					{/each}
				</ul>
			{/if}
		</section>
	{/if}
</div>
