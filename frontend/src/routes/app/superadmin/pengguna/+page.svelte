<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch, buildQuery } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import { formatDateTime, roleLabel } from '$lib/format';
	import type { AdminUserItem } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let users = $state<AdminUserItem[]>([]);
	let search = $state('');

	// Create form
	let newUsername = $state('');
	let newName = $state('');
	let newPassword = $state('');
	let newRole = $state<'student' | 'admin'>('student');
	let formError = $state('');
	let creating = $state(false);

	// Reset password panel
	let resetTarget = $state<AdminUserItem | null>(null);
	let resetPass = $state('');
	let resetting = $state(false);

	// Toggle active confirmation
	let toggleTarget = $state<AdminUserItem | null>(null);
	let toggleOpen = $state(false);
	let toggling = $state(false);

	$effect(() => {
		if (appState.authChecked && appState.user && appState.user.role !== 'superadmin') {
			void goto('/app', { replaceState: true });
		}
	});

	async function load() {
		loading = true;
		error = '';
		try {
			users = await apiFetch<AdminUserItem[]>(`/api/v1/superadmin/users${buildQuery({ q: search.trim() })}`);
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memuat daftar pengguna.';
		} finally {
			loading = false;
		}
	}

	async function createUser(e: SubmitEvent) {
		e.preventDefault();
		formError = '';
		creating = true;
		try {
			await apiFetch('/api/v1/superadmin/users', {
				method: 'POST',
				json: {
					username: newUsername.trim(),
					name: newName.trim(),
					initial_password: newPassword,
					role: newRole
				}
			});
			newUsername = '';
			newName = '';
			newPassword = '';
			newRole = 'student';
			appState.pushToast('success', 'Akun berhasil dibuat. Pengguna wajib mengganti password saat login pertama.');
			await load();
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			formError = eObj?.message ?? 'Gagal membuat akun.';
		} finally {
			creating = false;
		}
	}

	async function submitReset(e: SubmitEvent) {
		e.preventDefault();
		if (!resetTarget) return;
		resetting = true;
		try {
			await apiFetch(`/api/v1/superadmin/users/${resetTarget.id}/reset-password`, {
				method: 'POST',
				json: { new_password: resetPass }
			});
			appState.pushToast('success', `Password @${resetTarget.username} direset. Pengguna wajib menggantinya saat login.`);
			resetTarget = null;
			resetPass = '';
			await load();
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			appState.pushToast('error', eObj?.message ?? 'Gagal mereset password.');
		} finally {
			resetting = false;
		}
	}

	async function confirmToggle() {
		if (!toggleTarget) return;
		toggling = true;
		try {
			await apiFetch(`/api/v1/superadmin/users/${toggleTarget.id}/toggle-active`, { method: 'POST' });
			appState.pushToast('success', 'Status aktif akun diperbarui.');
			toggleOpen = false;
			toggleTarget = null;
			await load();
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			appState.pushToast('error', eObj?.message ?? 'Gagal mengubah status akun.');
		} finally {
			toggling = false;
		}
	}

	$effect(() => {
		if (appState.user?.role === 'superadmin') void load();
	});
</script>

<svelte:head>
	<title>Manajemen Pengguna | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-6">
	<div>
		<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">Manajemen Pengguna</h1>
		<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
			Buat akun siswa dan admin, reset password sementara, atau nonaktifkan akun. Username akun nonaktif tetap dipesan.
		</p>
	</div>

	<form class="card space-y-4 p-5" onsubmit={createUser}>
		<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">Tambah Akun Baru</h2>
		{#if formError}
			<p class="rounded-lg border p-3 text-sm" role="alert" style="background-color: var(--color-danger-soft); border-color: var(--color-danger); color: var(--color-danger-ink);">
				{formError}
			</p>
		{/if}
		<div class="grid grid-cols-1 gap-3 md:grid-cols-2 lg:grid-cols-4">
			<div>
				<label for="u-username" class="field-label">Username</label>
				<input id="u-username" type="text" bind:value={newUsername} placeholder="contoh: siswa.budi" class="field-input" required />
			</div>
			<div>
				<label for="u-name" class="field-label">Nama Lengkap</label>
				<input id="u-name" type="text" bind:value={newName} placeholder="Nama lengkap" class="field-input" required />
			</div>
			<div>
				<label for="u-pass" class="field-label">Password Awal</label>
				<input id="u-pass" type="password" bind:value={newPassword} minlength={8} placeholder="Minimal 8 karakter" class="field-input" required />
			</div>
			<div>
				<label for="u-role" class="field-label">Role</label>
				<select id="u-role" bind:value={newRole} class="field-input">
					<option value="student">Siswa</option>
					<option value="admin">Admin</option>
				</select>
			</div>
		</div>
		<div class="flex justify-end">
			<button type="submit" class="btn-primary" disabled={creating}>
				{creating ? 'Menyimpan...' : 'Buat Akun'}
			</button>
		</div>
	</form>

	{#if resetTarget}
		<form class="card space-y-3 p-5" style="border-color: var(--color-primary);" onsubmit={submitReset}>
			<div class="flex items-center justify-between gap-2">
				<h2 class="text-sm font-semibold">Reset Password: @{resetTarget.username} ({resetTarget.name})</h2>
				<button type="button" class="btn-ghost text-xs" onclick={() => { resetTarget = null; resetPass = ''; }}>Batal</button>
			</div>
			<div class="flex flex-col gap-2 sm:flex-row sm:items-end">
				<div class="flex-1">
					<label for="reset-pass" class="field-label">Password Sementara Baru</label>
					<input id="reset-pass" type="password" bind:value={resetPass} minlength={8} placeholder="Minimal 8 karakter" class="field-input" required />
				</div>
				<button type="submit" class="btn-primary shrink-0" disabled={resetting}>
					{resetting ? 'Mereset...' : 'Simpan Password Reset'}
				</button>
			</div>
			<p class="text-xs" style="color: var(--color-text-secondary);">
				Seluruh sesi aktif pengguna akan diakhiri dan pengguna wajib mengganti password saat login berikutnya.
			</p>
		</form>
	{/if}

	<div class="flex flex-col gap-2 sm:flex-row sm:items-center">
		<label for="u-search" class="sr-only">Cari pengguna</label>
		<input id="u-search" type="search" bind:value={search} placeholder="Cari username atau nama..." class="field-input max-w-sm" />
		<button type="button" class="btn-outline" onclick={load}>Cari</button>
	</div>

	{#if loading}
		<StateView mode="loading" title="Memuat daftar pengguna..." rows={5} />
	{:else if error}
		<StateView mode="error" description={error} onAction={load} />
	{:else if users.length === 0}
		<StateView mode="empty" title="Tidak ada pengguna ditemukan" description="Coba ubah kata kunci pencarian atau tambah akun baru." />
	{:else}
		<div class="card overflow-x-auto">
			<table class="w-full min-w-[760px] border-collapse text-left text-sm">
				<thead>
					<tr class="border-b text-xs font-semibold" style="border-color: var(--color-border); color: var(--color-text-secondary);">
						<th class="px-4 py-3">Akun</th>
						<th class="px-4 py-3">Role</th>
						<th class="px-4 py-3">Status</th>
						<th class="px-4 py-3">Login Terakhir</th>
						<th class="px-4 py-3 text-right">Aksi</th>
					</tr>
				</thead>
				<tbody>
					{#each users as u (u.id)}
						<tr class="border-b last:border-b-0" style="border-color: var(--color-border);">
							<td class="px-4 py-3">
								<span class="block font-medium" style="color: var(--color-text-primary);">{u.name}</span>
								<span class="text-xs" style="color: var(--color-text-secondary);">
									@{u.username}{u.must_change_password ? ' · Wajib ganti password' : ''}
								</span>
							</td>
							<td class="px-4 py-3 text-xs font-medium">{roleLabel(u.role)}</td>
							<td class="px-4 py-3 text-xs">
								<span
									class="rounded px-2 py-0.5 font-medium"
									style="
										background-color: {u.is_active ? 'var(--color-success-soft)' : 'var(--color-danger-soft)'};
										color: {u.is_active ? 'var(--color-success-ink)' : 'var(--color-danger-ink)'};
									"
								>
									{u.is_active ? 'Aktif' : 'Nonaktif'}
								</span>
							</td>
							<td class="px-4 py-3 text-xs tabular-nums" style="color: var(--color-text-secondary);">{formatDateTime(u.last_login_at)}</td>
							<td class="px-4 py-3 text-right">
								<div class="inline-flex flex-wrap justify-end gap-1.5">
									<button type="button" class="btn-outline !min-h-[34px] !px-2.5 text-xs" onclick={() => { resetTarget = u; resetPass = ''; }}>
										Reset Password
									</button>
									{#if u.id !== appState.user?.id}
										<button
											type="button"
											class="btn-outline !min-h-[34px] !px-2.5 text-xs"
											onclick={() => { toggleTarget = u; toggleOpen = true; }}
										>
											{u.is_active ? 'Nonaktifkan' : 'Aktifkan'}
										</button>
									{/if}
								</div>
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/if}
</div>

<ConfirmDialog
	bind:open={toggleOpen}
	title={toggleTarget?.is_active ? `Nonaktifkan @${toggleTarget.username}?` : `Aktifkan @${toggleTarget?.username}?`}
	description={toggleTarget?.is_active
		? 'Akun nonaktif tidak dapat login dan semua sesinya diakhiri. Data laporan dan riwayat tetap disimpan.'
		: 'Akun akan dapat login kembali menggunakan password yang berlaku.'}
	confirmLabel={toggleTarget?.is_active ? 'Nonaktifkan' : 'Aktifkan'}
	destructive={Boolean(toggleTarget?.is_active)}
	busy={toggling}
	onConfirm={confirmToggle}
/>
