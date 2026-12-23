<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import ReportForm from '$lib/components/ReportForm.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import type { ReportDetailResponse } from '$lib/types';

	const reportId = $derived(page.params.id ?? '');
	let loading = $state(true);
	let error = $state('');
	let report = $state<ReportDetailResponse | null>(null);

	$effect(() => {
		const id = reportId;
		if (!id) return;
		(async () => {
			loading = true;
			error = '';
			try {
				const res = await apiFetch<ReportDetailResponse>(`/api/v1/reports/${id}`);
				if (!res.permissions.can_edit) {
					error = 'Laporan ini tidak lagi dapat diedit karena melewati batas waktu 24 jam atau status bukan Menunggu.';
					return;
				}
				report = res;
			} catch (err: unknown) {
				const eObj = err as { message?: string };
				error = eObj?.message ?? 'Gagal memuat data laporan untuk diedit.';
			} finally {
				loading = false;
			}
		})();
	});

	async function submitEdit(fd: FormData) {
		await apiFetch(`/api/v1/reports/${reportId}`, { method: 'PUT', body: fd });
		appState.pushToast('success', 'Perubahan laporan berhasil disimpan.');
		await goto(`/app/laporan/${reportId}`);
	}
</script>

<svelte:head>
	<title>Edit Laporan | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-3xl space-y-5">
	<div>
		<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">Edit Laporan</h1>
		<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
			Pengeditan tersedia dalam {appState.branding.edit_window_hours} jam sejak dibuat selama status masih Menunggu.
		</p>
	</div>

	{#if loading}
		<StateView mode="loading" title="Memuat formulir edit..." rows={5} />
	{:else if error}
		<StateView mode="error" title="Tidak dapat mengedit laporan" description={error} actionLabel="Kembali ke Laporan" actionHref="/app/laporan/{reportId}" />
	{:else if report}
		<ReportForm
			mode="edit"
			initialTitle={report.title}
			initialDescription={report.description}
			initialCategoryId={report.category_id}
			initialLocationId={report.location_id}
			initialVisibility={report.visibility}
			existingAttachments={report.attachments}
			onSubmit={submitEdit}
		/>
	{/if}
</div>
