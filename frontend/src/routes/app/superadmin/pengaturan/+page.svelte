<script lang="ts">
	import { goto } from '$app/navigation';
	import { apiFetch } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import type { AppSettings } from '$lib/types';

	let loading = $state(true);
	let error = $state('');
	let saving = $state(false);
	let settings = $state<AppSettings | null>(null);

	$effect(() => {
		if (appState.authChecked && appState.user && appState.user.role !== 'superadmin') {
			void goto('/app', { replaceState: true });
		}
	});

	async function load() {
		loading = true;
		error = '';
		try {
			settings = await apiFetch<AppSettings>('/api/v1/superadmin/settings');
		} catch (err: unknown) {
			error = (err as { message?: string })?.message ?? 'Gagal memuat pengaturan sistem.';
		} finally {
			loading = false;
		}
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!settings) return;
		saving = true;
		try {
			settings = await apiFetch<AppSettings>('/api/v1/superadmin/settings', {
				method: 'PUT',
				json: settings
			});
			void appState.loadBranding();
			appState.pushToast('success', 'Pengaturan sistem berhasil disimpan dan dicatat ke audit log.');
		} catch (err: unknown) {
			appState.pushToast('error', (err as { message?: string })?.message ?? 'Gagal menyimpan pengaturan.');
		} finally {
			saving = false;
		}
	}

	$effect(() => {
		if (appState.user?.role === 'superadmin') void load();
	});
</script>

<svelte:head>
	<title>Pengaturan Sistem | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-4xl space-y-5">
	<div>
		<h1 class="text-2xl font-bold tracking-tight" style="color: var(--color-text-primary);">Pengaturan Sistem</h1>
		<p class="mt-1 text-sm" style="color: var(--color-text-secondary);">
			Rahasia infrastruktur dan kredensial database dikelola melalui environment server, bukan halaman ini.
		</p>
	</div>

	{#if loading}
		<StateView mode="loading" title="Memuat pengaturan..." rows={6} />
	{:else if error || !settings}
		<StateView mode="error" description={error} onAction={load} />
	{:else}
		<form class="card space-y-6 p-6" onsubmit={save}>
			<section class="grid grid-cols-1 gap-4 sm:grid-cols-2">
				<div>
					<label for="s-app" class="field-label">Nama Aplikasi</label>
					<input id="s-app" type="text" bind:value={settings.app_name} class="field-input" required />
				</div>
				<div>
					<label for="s-school" class="field-label">Nama Sekolah</label>
					<input id="s-school" type="text" bind:value={settings.school_name} class="field-input" required />
				</div>
			</section>

			<section class="border-t pt-5" style="border-color: var(--color-border);">
				<h2 class="mb-3 text-sm font-semibold">Target SLA (Jam Kalender 24/7)</h2>
				<div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
					<div>
						<label for="sla-d" class="field-label">Darurat</label>
						<input id="sla-d" type="number" min="1" max="720" bind:value={settings.sla_hours.darurat} class="field-input tabular-nums" />
					</div>
					<div>
						<label for="sla-t" class="field-label">Tinggi</label>
						<input id="sla-t" type="number" min="1" max="720" bind:value={settings.sla_hours.tinggi} class="field-input tabular-nums" />
					</div>
					<div>
						<label for="sla-s" class="field-label">Sedang</label>
						<input id="sla-s" type="number" min="1" max="1440" bind:value={settings.sla_hours.sedang} class="field-input tabular-nums" />
					</div>
					<div>
						<label for="sla-r" class="field-label">Rendah</label>
						<input id="sla-r" type="number" min="1" max="2160" bind:value={settings.sla_hours.rendah} class="field-input tabular-nums" />
					</div>
				</div>
			</section>

			<section class="border-t pt-5" style="border-color: var(--color-border);">
				<h2 class="mb-3 text-sm font-semibold">Lampiran &amp; Alur Waktu</h2>
				<div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
					<div>
						<label for="up-max" class="field-label">Maks. Foto</label>
						<input id="up-max" type="number" min="1" max="10" bind:value={settings.upload_max_photos} class="field-input tabular-nums" />
					</div>
					<div>
						<label for="up-mb" class="field-label">Maks. Ukuran (MB)</label>
						<input id="up-mb" type="number" min="1" max="20" bind:value={settings.upload_max_file_mb} class="field-input tabular-nums" />
					</div>
					<div>
						<label for="ed-hr" class="field-label">Batas Edit (Jam)</label>
						<input id="ed-hr" type="number" min="1" max="168" bind:value={settings.edit_window_hours} class="field-input tabular-nums" />
					</div>
					<div>
						<label for="cf-hr" class="field-label">Masa Keberatan (Jam)</label>
						<input id="cf-hr" type="number" min="12" max="336" bind:value={settings.resolution_confirm_hours} class="field-input tabular-nums" />
					</div>
				</div>
			</section>

			<section class="border-t pt-5" style="border-color: var(--color-border);">
				<h2 class="mb-3 text-sm font-semibold">Keamanan Akun, Notifikasi &amp; Backup</h2>
				<div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
					<div>
						<label for="lk-max" class="field-label">Maks. Gagal Login</label>
						<input id="lk-max" type="number" min="3" max="20" bind:value={settings.lockout_max_attempts} class="field-input tabular-nums" />
					</div>
					<div>
						<label for="lk-min" class="field-label">Durasi Kunci (Menit)</label>
						<input id="lk-min" type="number" min="1" max="1440" bind:value={settings.lockout_duration_minutes} class="field-input tabular-nums" />
					</div>
					<div>
						<label for="bk-ret" class="field-label">Retensi Backup (Hari)</label>
						<input id="bk-ret" type="number" min="7" max="365" bind:value={settings.backup_retention_days} class="field-input tabular-nums" />
					</div>
				</div>
				<label class="mt-4 inline-flex min-h-[44px] items-center gap-2 text-sm">
					<input type="checkbox" bind:checked={settings.notifications_enabled} class="h-4 w-4" />
					<span>Aktifkan notifikasi internal otomatis</span>
				</label>
			</section>

			<div class="flex justify-end border-t pt-4" style="border-color: var(--color-border);">
				<button type="submit" class="btn-primary" disabled={saving}>
					{saving ? 'Menyimpan...' : 'Simpan Pengaturan'}
				</button>
			</div>
		</form>
	{/if}
</div>
