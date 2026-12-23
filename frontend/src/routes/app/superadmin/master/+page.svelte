<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import type { CategoryAdminItem, LocationAdminItem } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let categories = $state<CategoryAdminItem[]>([]);
	let locations = $state<LocationAdminItem[]>([]);

	let catName = $state('');
	let catDesc = $state('');
	let catSensitive = $state(false);
	let locName = $state('');
	let locDesc = $state('');

	let deleteKind = $state<'category' | 'location'>('category');
	let deleteId = $state('');
	let deleteLabel = $state('');
	let deleteOpen = $state(false);
	let deleting = $state(false);

	$effect(() => {
		if (appState.authChecked && appState.user && appState.user.role !== 'superadmin') {
			void goto('/app', { replaceState: true });
		}
	});

	async function load() {
		loading = true;
		error = '';
		try {
			const [c, l] = await Promise.all([
				apiFetch<CategoryAdminItem[]>('/api/v1/superadmin/categories'),
				apiFetch<LocationAdminItem[]>('/api/v1/superadmin/locations')
			]);
			categories = c;
			locations = l;
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memuat kategori dan lokasi.';
		} finally {
			loading = false;
		}
	}

	async function addCategory(e: SubmitEvent) {
		e.preventDefault();
		try {
			await apiFetch('/api/v1/superadmin/categories', {
				method: 'POST',
				json: { name: catName.trim(), description: catDesc.trim() || null, is_sensitive: catSensitive, is_active: true }
			});
			catName = '';
			catDesc = '';
			catSensitive = false;
			appState.pushToast('success', 'Kategori ditambahkan.');
			await load();
		} catch (err: unknown) {
			appState.pushToast('error', (err as { message?: string })?.message ?? 'Gagal menambah kategori.');
		}
	}

	async function toggleCategory(c: CategoryAdminItem, field: 'is_active' | 'is_sensitive') {
		try {
			await apiFetch(`/api/v1/superadmin/categories/${c.id}`, {
				method: 'PATCH',
				json: {
					name: c.name,
					description: c.description,
					is_sensitive: field === 'is_sensitive' ? !c.is_sensitive : c.is_sensitive,
					is_active: field === 'is_active' ? !c.is_active : c.is_active
				}
			});
			appState.pushToast('success', 'Kategori diperbarui.');
			await load();
		} catch (err: unknown) {
			appState.pushToast('error', (err as { message?: string })?.message ?? 'Gagal memperbarui kategori.');
		}
	}

	async function addLocation(e: SubmitEvent) {
		e.preventDefault();
		try {
			await apiFetch('/api/v1/superadmin/locations', {
				method: 'POST',
				json: { name: locName.trim(), description: locDesc.trim() || null, is_active: true }
			});
			locName = '';
			locDesc = '';
			appState.pushToast('success', 'Lokasi ditambahkan.');
			await load();
		} catch (err: unknown) {
			appState.pushToast('error', (err as { message?: string })?.message ?? 'Gagal menambah lokasi.');
		}
	}

	async function toggleLocation(l: LocationAdminItem) {
		try {
			await apiFetch(`/api/v1/superadmin/locations/${l.id}`, {
				method: 'PATCH',
				json: { name: l.name, description: l.description, is_active: !l.is_active }
			});
			appState.pushToast('success', 'Lokasi diperbarui.');
			await load();
		} catch (err: unknown) {
			appState.pushToast('error', (err as { message?: string })?.message ?? 'Gagal memperbarui lokasi.');
		}
	}

	async function confirmDelete() {
		deleting = true;
		try {
			const path = deleteKind === 'category' ? `/api/v1/superadmin/categories/${deleteId}` : `/api/v1/superadmin/locations/${deleteId}`;
			await apiFetch(path, { method: 'DELETE' });
			appState.pushToast('success', 'Data dihapus.');
			deleteOpen = false;
			await load();
		} catch (err: unknown) {
			appState.pushToast('error', (err as { message?: string })?.message ?? 'Gagal menghapus data.');
		} finally {
			deleting = false;
		}
	}

	$effect(() => {
		if (appState.user?.role === 'superadmin') void load();
	});
</script>

<svelte:head>
	<title>Kategori &amp; Lokasi | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-6">
	<div>
		<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">Kategori &amp; Lokasi</h1>
		<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
			Kategori atau lokasi yang sudah dipakai laporan tidak dapat dihapus; nonaktifkan agar tidak muncul di laporan baru.
		</p>
	</div>

	{#if loading}
		<StateView mode="loading" title="Memuat master data..." rows={5} />
	{:else if error}
		<StateView mode="error" description={error} onAction={load} />
	{:else}
		<div class="grid grid-cols-1 gap-6 xl:grid-cols-2">
			<!-- Categories -->
			<section class="space-y-4">
				<form class="card space-y-3 p-5" onsubmit={addCategory}>
					<h2 class="text-base font-semibold">Tambah Kategori</h2>
					<div>
						<label for="cat-name" class="field-label">Nama Kategori</label>
						<input id="cat-name" type="text" bind:value={catName} class="field-input" required />
					</div>
					<div>
						<label for="cat-desc" class="field-label">Deskripsi (Opsional)</label>
						<input id="cat-desc" type="text" bind:value={catDesc} class="field-input" />
					</div>
					<label class="inline-flex min-h-[40px] items-center gap-2 text-sm">
						<input type="checkbox" bind:checked={catSensitive} class="h-4 w-4" />
						<span>Kategori sensitif (otomatis Private)</span>
					</label>
					<button type="submit" class="btn-primary">Simpan Kategori</button>
				</form>

				<div class="card overflow-x-auto">
					<table class="w-full border-collapse text-left text-sm">
						<thead>
							<tr class="border-b text-xs font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
								<th class="px-4 py-3">Kategori</th>
								<th class="px-4 py-3">Laporan</th>
								<th class="px-4 py-3 text-right">Aksi</th>
							</tr>
						</thead>
						<tbody>
							{#each categories as c (c.id)}
								<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
									<td class="px-4 py-3">
										<div class="flex flex-wrap items-center gap-1.5">
											<span class="font-medium">{c.name}</span>
											{#if c.is_sensitive}<StatusBadge kind="sensitive" />{/if}
											{#if !c.is_active}<span class="rounded px-1.5 py-0.5 text-[11px]" style="background-color: var(--color-surface-elevated); color: var(--color-text-secondary);">Nonaktif</span>{/if}
										</div>
									</td>
									<td class="px-4 py-3 tabular-nums text-xs">{c.report_count}</td>
									<td class="px-4 py-3 text-right">
										<div class="inline-flex flex-wrap justify-end gap-1">
											<button type="button" class="btn-outline !min-h-[32px] !px-2 text-xs" onclick={() => toggleCategory(c, 'is_sensitive')}>
												{c.is_sensitive ? 'Non-sensitif' : 'Sensitif'}
											</button>
											<button type="button" class="btn-outline !min-h-[32px] !px-2 text-xs" onclick={() => toggleCategory(c, 'is_active')}>
												{c.is_active ? 'Nonaktifkan' : 'Aktifkan'}
											</button>
											{#if c.report_count === 0}
												<button type="button" class="btn-danger !min-h-[32px] !px-2 text-xs" onclick={() => { deleteKind = 'category'; deleteId = c.id; deleteLabel = c.name; deleteOpen = true; }}>
													Hapus
												</button>
											{/if}
										</div>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>

			<!-- Locations -->
			<section class="space-y-4">
				<form class="card space-y-3 p-5" onsubmit={addLocation}>
					<h2 class="text-base font-semibold">Tambah Lokasi</h2>
					<div>
						<label for="loc-name" class="field-label">Nama Lokasi</label>
						<input id="loc-name" type="text" bind:value={locName} class="field-input" required />
					</div>
					<div>
						<label for="loc-desc" class="field-label">Deskripsi (Opsional)</label>
						<input id="loc-desc" type="text" bind:value={locDesc} class="field-input" />
					</div>
					<button type="submit" class="btn-primary">Simpan Lokasi</button>
				</form>

				<div class="card overflow-x-auto">
					<table class="w-full border-collapse text-left text-sm">
						<thead>
							<tr class="border-b text-xs font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
								<th class="px-4 py-3">Lokasi</th>
								<th class="px-4 py-3">Laporan</th>
								<th class="px-4 py-3 text-right">Aksi</th>
							</tr>
						</thead>
						<tbody>
							{#each locations as l (l.id)}
								<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
									<td class="px-4 py-3">
										<div class="flex flex-wrap items-center gap-1.5">
											<span class="font-medium">{l.name}</span>
											{#if !l.is_active}<span class="rounded px-1.5 py-0.5 text-[11px]" style="background-color: var(--color-surface-elevated); color: var(--color-text-secondary);">Nonaktif</span>{/if}
										</div>
									</td>
									<td class="px-4 py-3 tabular-nums text-xs">{l.report_count}</td>
									<td class="px-4 py-3 text-right">
										<div class="inline-flex flex-wrap justify-end gap-1">
											<button type="button" class="btn-outline !min-h-[32px] !px-2 text-xs" onclick={() => toggleLocation(l)}>
												{l.is_active ? 'Nonaktifkan' : 'Aktifkan'}
											</button>
											{#if l.report_count === 0}
												<button type="button" class="btn-danger !min-h-[32px] !px-2 text-xs" onclick={() => { deleteKind = 'location'; deleteId = l.id; deleteLabel = l.name; deleteOpen = true; }}>
													Hapus
												</button>
											{/if}
										</div>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>
		</div>
	{/if}
</div>

<ConfirmDialog
	bind:open={deleteOpen}
	title="Hapus {deleteLabel}?"
	description="Item ini belum digunakan oleh laporan mana pun dan akan dihapus permanen."
	confirmLabel="Hapus"
	destructive={true}
	busy={deleting}
	onConfirm={confirmDelete}
/>
