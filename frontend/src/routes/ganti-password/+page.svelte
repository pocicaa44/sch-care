<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import Icon from '$lib/components/Icon.svelte';

	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let error = $state('');
	let loading = $state(false);

	const forced = $derived(Boolean(appState.user?.must_change_password));

	$effect(() => {
		if (appState.authChecked && !appState.user) {
			void goto('/');
		}
	});

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if (newPassword.length < 8) {
			error = 'Password baru minimal 8 karakter.';
			return;
		}
		if (newPassword !== confirmPassword) {
			error = 'Konfirmasi password baru tidak cocok.';
			return;
		}
		loading = true;
		try {
			await apiFetch('/api/v1/auth/change-password', {
				method: 'POST',
				json: {
					current_password: currentPassword,
					new_password: newPassword,
					confirm_password: confirmPassword
				}
			});
			if (appState.user) {
				appState.user = { ...appState.user, must_change_password: false };
			}
			appState.pushToast('success', 'Password berhasil diperbarui.');
			if (appState.user?.role === 'student') {
				await goto('/app/feed');
			} else {
				await goto('/app/admin');
			}
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Gagal memperbarui password.';
		} finally {
			loading = false;
		}
	}

	async function logout() {
		try {
			await apiFetch('/api/v1/auth/logout', { method: 'POST' });
		} catch {
			// Ignore logout failure.
		}
		appState.clearAuth();
		await goto('/');
	}
</script>

<svelte:head>
	<title>Ganti Password | {appState.branding.app_name}</title>
</svelte:head>

<div class="flex min-h-dvh items-center justify-center px-4 py-10" style="background-color: var(--color-background);">
	<main class="w-full max-w-md">
		<div class="mb-5 flex items-center gap-3">
			<span class="inline-flex h-11 w-11 items-center justify-center rounded-lg border" style="background-color: var(--color-primary-soft); border-color: var(--color-border); color: var(--color-primary-ink);">
				<Icon name="key" size={20} />
			</span>
			<div>
				<h1 class="text-xl font-bold" style="color: var(--color-text-primary);">Ganti Password</h1>
				<p class="text-xs" style="color: var(--color-text-secondary);">
					{appState.user ? `@${appState.user.username}` : 'Akun Anda'}
				</p>
			</div>
		</div>

		{#if forced}
			<div
				class="mb-4 rounded-lg border p-3.5 text-sm"
				style="background-color: var(--color-warning-soft); border-color: var(--color-warning); color: var(--color-warning-ink);"
			>
				Anda menggunakan password awal atau hasil reset. Ganti password sekarang untuk melanjutkan ke aplikasi.
			</div>
		{/if}

		<form class="card space-y-4 p-6" onsubmit={handleSubmit} novalidate>
			{#if error}
				<div
					class="rounded-lg border p-3 text-sm"
					role="alert"
					style="background-color: var(--color-danger-soft); border-color: var(--color-danger); color: var(--color-danger-ink);"
				>
					{error}
				</div>
			{/if}

			<div>
				<label for="cp-current" class="field-label">Password Saat Ini</label>
				<input id="cp-current" type="password" autocomplete="current-password" bind:value={currentPassword} class="field-input" required />
			</div>
			<div>
				<label for="cp-new" class="field-label">Password Baru</label>
				<input id="cp-new" type="password" autocomplete="new-password" bind:value={newPassword} minlength={8} class="field-input" required />
				<p class="field-hint">Minimal 8 karakter dan berbeda dari password saat ini.</p>
			</div>
			<div>
				<label for="cp-confirm" class="field-label">Konfirmasi Password Baru</label>
				<input id="cp-confirm" type="password" autocomplete="new-password" bind:value={confirmPassword} minlength={8} class="field-input" required />
			</div>

			<div class="flex flex-col-reverse gap-2 pt-2 sm:flex-row sm:justify-between">
				{#if forced}
					<button type="button" class="btn-outline" onclick={logout}>Keluar</button>
				{:else}
					<a href={appState.user?.role === 'student' ? '/app/feed' : '/app/admin'} class="btn-outline">Kembali</a>
				{/if}
				<button type="submit" class="btn-primary" disabled={loading}>
					{loading ? 'Menyimpan...' : 'Simpan Password Baru'}
				</button>
			</div>
		</form>
	</main>
</div>
