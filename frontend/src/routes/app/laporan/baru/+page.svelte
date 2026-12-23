<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import ReportForm from '$lib/components/ReportForm.svelte';

	async function submitCreate(fd: FormData) {
		const res = await apiFetch<{ id: string; message: string }>('/api/v1/reports', {
			method: 'POST',
			body: fd
		});
		appState.pushToast('success', res.message);
		void appState.refreshUnread();
		await goto(`/app/laporan/${res.id}`);
	}
</script>

<svelte:head>
	<title>Buat Laporan | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-3xl space-y-5">
	<div>
		<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">
			Buat Laporan Baru
		</h1>
		<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
			Laporan yang dikirim akan langsung tercatat dengan status Menunggu. Kategori sensitif otomatis bersifat Private.
		</p>
	</div>

	<ReportForm mode="create" onSubmit={submitCreate} />
</div>
