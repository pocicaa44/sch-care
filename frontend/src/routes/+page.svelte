<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import type { Appearance, AuthResponse } from '$lib/types';

	let username = $state('');
	let password = $state('');
	let showPassword = $state(false);
	let error = $state('');
	let loading = $state(false);

	$effect(() => {
		if (!appState.authChecked || !appState.user) return;
		if (appState.user.must_change_password) {
			void goto('/ganti-password');
		} else if (appState.user.role === 'student') {
			void goto('/app/feed');
		} else {
			void goto('/app/admin');
		}
	});

	async function handleLogin(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if (!username.trim() || !password) {
			error = 'Username dan password wajib diisi.';
			return;
		}
		loading = true;
		try {
			const res = await apiFetch<AuthResponse>('/api/v1/auth/login', {
				method: 'POST',
				json: { username: username.trim(), password }
			});
			appState.setAuth(res);
			if (res.user.must_change_password) {
				await goto('/ganti-password');
			} else if (res.user.role === 'student') {
				await goto('/app/feed');
			} else {
				await goto('/app/admin');
			}
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Login gagal. Periksa kembali username dan password Anda.';
		} finally {
			loading = false;
		}
	}

	function cycleTheme() {
		const order: Appearance[] = ['light', 'dark', 'system'];
		const next = order[(order.indexOf(appState.appearance) + 1) % order.length];
		appState.setAppearance(next);
	}
</script>

<svelte:head>
	<title>Masuk | {appState.branding.app_name}</title>
</svelte:head>

<div class="flex min-h-dvh flex-col" style="background-color: var(--color-background);">
	<header class="flex items-center justify-between px-4 py-3 sm:px-8">
		<span class="text-xs font-medium" style="color: var(--color-text-secondary);">
			{appState.branding.school_name}
		</span>
		<button type="button" class="btn-ghost text-xs" onclick={cycleTheme} aria-label="Ganti mode tampilan">
			<Icon
				name={appState.appearance === 'dark' ? 'moon' : appState.appearance === 'light' ? 'sun' : 'monitor'}
				size={16}
			/>
			<span>{appState.appearance === 'dark' ? 'Gelap' : appState.appearance === 'light' ? 'Terang' : 'Sistem'}</span>
		</button>
	</header>

	<main class="flex flex-1 items-center justify-center px-4 pb-12 pt-4">
		<div class="w-full max-w-md">
			<div class="mb-6 flex flex-col items-center text-center">
				<span class="inline-flex h-16 w-16 items-center justify-center rounded-xl border bg-white p-2" style="border-color: var(--color-border);">
					<img src="/logo.png" alt="Logo SCH Care" width="48" height="48" class="h-12 w-12 object-contain" fetchpriority="high" />
				</span>
				<h1 class="mt-4 text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">
					Masuk ke {appState.branding.app_name}
				</h1>
				<p class="mt-1.5 text-sm" style="color: var(--color-text-secondary);">
					Portal tunggal pelaporan fasilitas dan masalah sekolah untuk siswa, admin, dan superadmin.
				</p>
			</div>

			<form class="card space-y-4 p-6" onsubmit={handleLogin} novalidate>
				{#if error}
					<div
						class="flex items-start gap-2 rounded-lg border p-3 text-sm"
						role="alert"
						style="background-color: var(--color-danger-soft); border-color: var(--color-danger); color: var(--color-danger-ink);"
					>
						<span class="mt-0.5 shrink-0"><Icon name="alert" size={16} /></span>
						<span>{error}</span>
					</div>
				{/if}

				<div>
					<label for="login-username" class="field-label">Username</label>
					<input
						id="login-username"
						type="text"
						autocomplete="username"
						bind:value={username}
						placeholder="Masukkan username sekolah"
						class="field-input"
						required
					/>
				</div>

				<div>
					<label for="login-password" class="field-label">Password</label>
					<div class="relative">
						<input
							id="login-password"
							type={showPassword ? 'text' : 'password'}
							autocomplete="current-password"
							bind:value={password}
							placeholder="Masukkan password"
							class="field-input pr-12"
							required
						/>
						<button
							type="button"
							onclick={() => (showPassword = !showPassword)}
							aria-label={showPassword ? 'Sembunyikan password' : 'Tampilkan password'}
							class="absolute right-1 top-1 inline-flex h-[36px] w-[36px] items-center justify-center rounded-md"
							style="color: var(--color-text-secondary);"
						>
							<Icon name={showPassword ? 'eye-off' : 'eye'} size={18} />
						</button>
					</div>
				</div>

				<button type="submit" class="btn-primary w-full" disabled={loading}>
					{loading ? 'Memeriksa akun...' : 'Masuk'}
				</button>
			</form>

			<p class="mt-5 text-center text-xs leading-relaxed" style="color: var(--color-text-secondary);">
				Tidak ada pendaftaran mandiri. Jika belum memiliki akun atau lupa password, hubungi superadmin sekolah.
			</p>
		</div>
	</main>
</div>
