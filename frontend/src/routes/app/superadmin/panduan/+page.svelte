<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import type { FaqGuideItem } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let items = $state<FaqGuideItem[]>([]);

	let editId = $state<string | null>(null);
	let kind = $state<'faq' | 'guide'>('faq');
	let audience = $state<'student' | 'admin' | 'all'>('all');
	let title = $state('');
	let content = $state('');
	let sortOrder = $state(10);
	let isPublished = $state(true);
	let saving = $state(false);

	let deleteId = $state('');
	let deleteOpen = $state(false);

	$effect(() => {
		if (appState.authChecked && appState.user && appState.user.role !== 'superadmin') {
			void goto('/app', { replaceState: true });
		}
	});

	async function load() {
		loading = true;
		error = '';
		try {
			items = await apiFetch<FaqGuideItem[]>('/api/v1/superadmin/faqs');
		} catch (err: unknown) {
			error = (err as { message?: string })?.message ?? 'Gagal memuat daftar panduan.';
		} finally {
			loading = false;
		}
	}

	function resetForm() {
		editId = null;
		kind = 'faq';
		audience = 'all';
		title = '';
		content = '';
		sortOrder = 10;
		isPublished = true;
	}

	function startEdit(item: FaqGuideItem) {
		editId = item.id;
		kind = item.kind;
		audience = item.audience;
		title = item.title;
		content = item.content;
		sortOrder = item.sort_order;
		isPublished = item.is_published;
	}

	async function submitForm(e: SubmitEvent) {
		e.preventDefault();
		saving = true;
		try {
			const payload = { kind, audience, title: title.trim(), content: content.trim(), sort_order: sortOrder, is_published: isPublished };
			if (editId) {
				await apiFetch(`/api/v1/superadmin/faqs/${editId}`, { method: 'PATCH', json: payload });
				appState.pushToast('success', 'Konten diperbarui.');
			} else {
				await apiFetch('/api/v1/superadmin/faqs', { method: 'POST', json: payload });
				appState.pushToast('success', 'Konten ditambahkan.');
			}
			resetForm();
			await load();
		} catch (err: unknown) {
			appState.pushToast('error', (err as { message?: string })?.message ?? 'Gagal menyimpan konten.');
		} finally {
			saving = false;
		}
	}

	async function confirmDelete() {
		try {
			await apiFetch(`/api/v1/superadmin/faqs/${deleteId}`, { method: 'DELETE' });
			appState.pushToast('success', 'Konten dihapus.');
			deleteOpen = false;
			await load();
		} catch (err: unknown) {
			appState.pushToast('error', (err as { message?: string })?.message ?? 'Gagal menghapus konten.');
		}
	}

	$effect(() => {
		if (appState.user?.role === 'superadmin') void load();
	});
</script>

<svelte:head>
	<title>Kelola FAQ &amp; Panduan | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-5xl space-y-6">
	<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">Kelola FAQ &amp; Panduan</h1>

	<form class="card space-y-4 p-5" onsubmit={submitForm}>
		<div class="flex items-center justify-between">
			<h2 class="text-base font-semibold">{editId ? 'Edit Konten' : 'Tambah Konten Baru'}</h2>
			{#if editId}
				<button type="button" class="btn-ghost text-xs" onclick={resetForm}>Batal edit</button>
			{/if}
		</div>
		<div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
			<div>
				<label for="f-kind" class="field-label">Jenis</label>
				<select id="f-kind" bind:value={kind} class="field-input">
					<option value="faq">FAQ</option>
					<option value="guide">Panduan</option>
				</select>
			</div>
			<div>
				<label for="f-aud" class="field-label">Audiens</label>
				<select id="f-aud" bind:value={audience} class="field-input">
					<option value="all">Semua</option>
					<option value="student">Siswa</option>
					<option value="admin">Admin</option>
				</select>
			</div>
			<div>
				<label for="f-sort" class="field-label">Urutan</label>
				<input id="f-sort" type="number" bind:value={sortOrder} class="field-input tabular-nums" />
			</div>
		</div>
		<div>
			<label for="f-title" class="field-label">Judul</label>
			<input id="f-title" type="text" bind:value={title} class="field-input" required />
		</div>
		<div>
			<label for="f-content" class="field-label">Isi Konten</label>
			<textarea id="f-content" rows={4} bind:value={content} class="field-input" required></textarea>
		</div>
		<div class="flex flex-wrap items-center justify-between gap-2">
			<label class="inline-flex min-h-[44px] items-center gap-2 text-sm">
				<input type="checkbox" bind:checked={isPublished} class="h-4 w-4" />
				<span>Publikasikan</span>
			</label>
			<button type="submit" class="btn-primary" disabled={saving}>
				{saving ? 'Menyimpan...' : editId ? 'Simpan Perubahan' : 'Tambah Konten'}
			</button>
		</div>
	</form>

	{#if loading}
		<StateView mode="loading" title="Memuat konten..." rows={4} />
	{:else if error}
		<StateView mode="error" description={error} onAction={load} />
	{:else if items.length === 0}
		<StateView mode="empty" title="Belum ada konten FAQ atau panduan" />
	{:else}
		<div class="card divide-y" style="border-color: var(--color-border);">
			{#each items as item (item.id)}
				<div class="flex flex-col gap-3 p-4 sm:flex-row sm:items-start sm:justify-between">
					<div class="min-w-0">
						<div class="flex flex-wrap items-center gap-2 text-xs" style="color: var(--color-text-secondary);">
							<span class="rounded px-1.5 py-0.5 font-medium uppercase" style="background-color: var(--color-surface-elevated);">{item.kind}</span>
							<span>Audiens: {item.audience}</span>
							<span>{item.is_published ? 'Dipublikasikan' : 'Draf'}</span>
						</div>
						<p class="mt-1.5 font-semibold" style="color: var(--color-text-primary);">{item.title}</p>
						<p class="mt-1 line-clamp-2 text-sm" style="color: var(--color-text-secondary);">{item.content}</p>
					</div>
					<div class="flex shrink-0 gap-1.5">
						<button type="button" class="btn-outline !min-h-[36px] !px-3 text-xs" onclick={() => startEdit(item)}>Edit</button>
						<button type="button" class="btn-danger !min-h-[36px] !px-3 text-xs" onclick={() => { deleteId = item.id; deleteOpen = true; }}>Hapus</button>
					</div>
				</div>
			{/each}
		</div>
	{/if}
</div>

<ConfirmDialog
	bind:open={deleteOpen}
	title="Hapus konten ini?"
	description="Konten FAQ/panduan akan dihapus permanen dan tidak lagi tampil kepada pengguna."
	confirmLabel="Hapus"
	destructive={true}
	onConfirm={confirmDelete}
/>
