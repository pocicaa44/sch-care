<script lang="ts">
	import { onDestroy } from 'svelte';
	import { apiFetch, attachmentUrl } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import type { AttachmentDto, CatalogResponse, Visibility } from '$lib/types';
	import Icon from './Icon.svelte';

	let {
		mode = 'create',
		initialTitle = '',
		initialDescription = '',
		initialCategoryId = '',
		initialLocationId = '',
		initialVisibility = 'public' as Visibility,
		existingAttachments = [] as AttachmentDto[],
		onSubmit
	}: {
		mode?: 'create' | 'edit';
		initialTitle?: string;
		initialDescription?: string;
		initialCategoryId?: string;
		initialLocationId?: string;
		initialVisibility?: Visibility;
		existingAttachments?: AttachmentDto[];
		onSubmit: (formData: FormData) => Promise<void>;
	} = $props();

	let catalog = $state<CatalogResponse>({ categories: [], locations: [] });
	let catalogError = $state('');
	let title = $state('');
	let description = $state('');
	let categoryId = $state('');
	let locationId = $state('');
	let visibility = $state<Visibility>('public');
	let removedIds = $state<string[]>([]);
	let newFiles = $state<{ file: File; previewUrl: string }[]>([]);
	let initialized = false;

	$effect(() => {
		if (!initialized) {
			title = initialTitle;
			description = initialDescription;
			categoryId = initialCategoryId;
			locationId = initialLocationId;
			visibility = initialVisibility;
			initialized = true;
		}
	});

	let fieldErrors = $state<Record<string, string>>({});
	let formError = $state('');
	let submitting = $state(false);

	// Optional WebRTC camera capture (preserves legacy feature).
	let cameraOpen = $state(false);
	let cameraError = $state('');
	let facingMode = $state<'environment' | 'user'>('environment');
	let videoEl = $state<HTMLVideoElement | null>(null);
	let stream: MediaStream | null = null;

	const maxPhotos = $derived(appState.branding.upload_max_photos || 5);
	const maxMb = $derived(appState.branding.upload_max_file_mb || 5);

	const selectedCategory = $derived(catalog.categories.find((c) => c.id === categoryId) ?? null);
	const isSensitive = $derived(Boolean(selectedCategory?.is_sensitive));
	const keptExisting = $derived(existingAttachments.filter((a) => !removedIds.includes(a.id)));
	const totalPhotos = $derived(keptExisting.length + newFiles.length);

	$effect(() => {
		if (isSensitive) visibility = 'private';
	});

	$effect(() => {
		(async () => {
			try {
				catalog = await apiFetch<CatalogResponse>('/api/v1/catalog');
			} catch {
				catalogError = 'Gagal memuat daftar kategori dan lokasi. Muat ulang halaman untuk mencoba lagi.';
			}
		})();
	});

	function validateFiles(incoming: File[]) {
		formError = '';
		const allowed = ['image/jpeg', 'image/png', 'image/webp'];
		const accepted: { file: File; previewUrl: string }[] = [];

		for (const file of incoming) {
			if (totalPhotos + accepted.length >= maxPhotos) {
				formError = `Maksimal ${maxPhotos} foto per laporan.`;
				break;
			}
			if (!allowed.includes(file.type)) {
				formError = 'Hanya file gambar JPEG, PNG, atau WEBP yang diizinkan.';
				continue;
			}
			if (file.size > maxMb * 1024 * 1024) {
				formError = `Ukuran file "${file.name}" melebihi batas ${maxMb} MB.`;
				continue;
			}
			accepted.push({ file, previewUrl: URL.createObjectURL(file) });
		}
		if (accepted.length > 0) {
			newFiles = [...newFiles, ...accepted];
		}
	}

	function handleFileInput(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		if (input.files && input.files.length > 0) {
			validateFiles(Array.from(input.files));
		}
		input.value = '';
	}

	function removeNewFile(idx: number) {
		const target = newFiles[idx];
		if (target) URL.revokeObjectURL(target.previewUrl);
		newFiles = newFiles.filter((_, i) => i !== idx);
	}

	function toggleRemoveExisting(id: string) {
		if (removedIds.includes(id)) {
			removedIds = removedIds.filter((r) => r !== id);
		} else {
			removedIds = [...removedIds, id];
		}
	}

	async function startCamera() {
		cameraError = '';
		cameraOpen = true;
		try {
			stopCameraStream();
			if (!navigator.mediaDevices?.getUserMedia) {
				cameraError = 'Perangkat atau browser ini tidak mendukung akses kamera langsung.';
				return;
			}
			stream = await navigator.mediaDevices.getUserMedia({
				video: { facingMode },
				audio: false
			});
			if (videoEl) {
				videoEl.srcObject = stream;
				await videoEl.play();
			}
		} catch {
			cameraError = 'Izin kamera ditolak atau kamera tidak tersedia.';
		}
	}

	function stopCameraStream() {
		if (stream) {
			for (const track of stream.getTracks()) track.stop();
			stream = null;
		}
	}

	function closeCamera() {
		stopCameraStream();
		cameraOpen = false;
		cameraError = '';
	}

	async function flipCamera() {
		facingMode = facingMode === 'environment' ? 'user' : 'environment';
		await startCamera();
	}

	function capturePhoto() {
		if (!videoEl || totalPhotos >= maxPhotos) return;
		const w = videoEl.videoWidth || 1280;
		const h = videoEl.videoHeight || 720;
		const canvas = document.createElement('canvas');
		canvas.width = w;
		canvas.height = h;
		const ctx = canvas.getContext('2d');
		if (!ctx) return;
		ctx.drawImage(videoEl, 0, 0, w, h);
		canvas.toBlob(
			(blob) => {
				if (!blob) return;
				const f = new File([blob], `kamera-${Date.now()}.jpg`, { type: 'image/jpeg' });
				validateFiles([f]);
				closeCamera();
			},
			'image/jpeg',
			0.9
		);
	}

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		fieldErrors = {};
		formError = '';

		if (title.trim().length < 5) fieldErrors.title = 'Judul laporan minimal 5 karakter.';
		if (description.trim().length < 10) fieldErrors.description = 'Deskripsi laporan minimal 10 karakter.';
		if (!categoryId) fieldErrors.category_id = 'Pilih kategori laporan.';
		if (!locationId) fieldErrors.location_id = 'Pilih lokasi kejadian.';
		if (Object.keys(fieldErrors).length > 0) return;

		const fd = new FormData();
		fd.append('title', title.trim());
		fd.append('description', description.trim());
		fd.append('category_id', categoryId);
		fd.append('location_id', locationId);
		fd.append('visibility', isSensitive ? 'private' : visibility);
		if (mode === 'edit' && removedIds.length > 0) {
			fd.append('delete_attachment_ids', removedIds.join(','));
		}
		for (const item of newFiles) {
			fd.append('photos', item.file);
		}

		submitting = true;
		try {
			await onSubmit(fd);
		} catch (err: unknown) {
			const eObj = err as { message?: string; fields?: Record<string, string> };
			if (eObj?.fields) fieldErrors = eObj.fields;
			formError = eObj?.message ?? 'Gagal menyimpan laporan. Periksa input Anda dan coba kembali.';
		} finally {
			submitting = false;
		}
	}

	onDestroy(() => {
		stopCameraStream();
		for (const item of newFiles) URL.revokeObjectURL(item.previewUrl);
	});
</script>

<form class="card space-y-5 p-5 sm:p-6" onsubmit={handleSubmit} novalidate>
	{#if catalogError}
		<div
			class="rounded-lg border p-3 text-sm"
			role="alert"
			style="background-color: var(--color-danger-soft); border-color: var(--color-danger); color: var(--color-danger-ink);"
		>
			{catalogError}
		</div>
	{/if}

	{#if formError}
		<div
			class="rounded-lg border p-3 text-sm"
			role="alert"
			style="background-color: var(--color-danger-soft); border-color: var(--color-danger); color: var(--color-danger-ink);"
		>
			{formError}
		</div>
	{/if}

	<div>
		<label for="rf-title" class="field-label">Judul Laporan</label>
		<input
			id="rf-title"
			type="text"
			maxlength={160}
			bind:value={title}
			placeholder="Contoh: Lampu kelas XI-A mati di baris depan"
			class="field-input"
			required
			aria-invalid={Boolean(fieldErrors.title)}
		/>
		<div class="mt-1 flex justify-between gap-2">
			{#if fieldErrors.title}
				<p class="field-error">{fieldErrors.title}</p>
			{:else}
				<p class="field-hint">Ringkas dan spesifik agar mudah ditindaklanjuti.</p>
			{/if}
			<span class="text-xs tabular-nums" style="color: var(--color-text-secondary);">
				{title.length}/160
			</span>
		</div>
	</div>

	<div class="grid grid-cols-1 gap-4 md:grid-cols-2">
		<div>
			<label for="rf-category" class="field-label">Kategori</label>
			<select
				id="rf-category"
				bind:value={categoryId}
				class="field-input"
				required
				aria-invalid={Boolean(fieldErrors.category_id)}
			>
				<option value="">Pilih kategori...</option>
				{#each catalog.categories as cat (cat.id)}
					<option value={cat.id}>
						{cat.name}{cat.is_sensitive ? ' (Otomatis Private)' : ''}
					</option>
				{/each}
			</select>
			{#if fieldErrors.category_id}<p class="field-error">{fieldErrors.category_id}</p>{/if}
		</div>

		<div>
			<label for="rf-location" class="field-label">Lokasi</label>
			<select
				id="rf-location"
				bind:value={locationId}
				class="field-input"
				required
				aria-invalid={Boolean(fieldErrors.location_id)}
			>
				<option value="">Pilih lokasi...</option>
				{#each catalog.locations as loc (loc.id)}
					<option value={loc.id}>{loc.name}</option>
				{/each}
			</select>
			{#if fieldErrors.location_id}<p class="field-error">{fieldErrors.location_id}</p>{/if}
		</div>
	</div>

	<div>
		<label for="rf-desc" class="field-label">Deskripsi Masalah</label>
		<textarea
			id="rf-desc"
			rows={5}
			maxlength={4000}
			bind:value={description}
			placeholder="Jelaskan kondisi yang ditemukan, sejak kapan terjadi, dan detail lain yang membantu admin."
			class="field-input"
			required
			aria-invalid={Boolean(fieldErrors.description)}
		></textarea>
		<div class="mt-1 flex justify-between gap-2">
			{#if fieldErrors.description}
				<p class="field-error">{fieldErrors.description}</p>
			{:else}
				<p class="field-hint">Jangan cantumkan password atau data rahasia lain.</p>
			{/if}
			<span class="text-xs tabular-nums" style="color: var(--color-text-secondary);">
				{description.length}/4000
			</span>
		</div>
	</div>

	<fieldset>
		<legend class="field-label">Visibilitas Laporan</legend>
		{#if isSensitive}
			<div
				class="flex items-start gap-2.5 rounded-lg border p-3 text-sm"
				style="background-color: var(--color-warning-soft); border-color: var(--color-warning); color: var(--color-warning-ink);"
			>
				<span class="mt-0.5 shrink-0"><Icon name="shield" size={16} /></span>
				<span>
					Kategori ini ditandai sensitif sehingga laporan otomatis bersifat <strong>Private</strong> dan
					hanya dapat dilihat oleh Anda, admin, dan superadmin.
				</span>
			</div>
		{:else}
			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
				<label
					class="flex min-h-[44px] items-start gap-3 rounded-lg border p-3.5"
					style="
						border-color: {visibility === 'public' ? 'var(--color-primary)' : 'var(--color-border)'};
						background-color: {visibility === 'public' ? 'var(--color-primary-soft)' : 'var(--color-surface)'};
					"
				>
					<input
						type="radio"
						name="visibility"
						value="public"
						checked={visibility === 'public'}
						onchange={() => (visibility = 'public')}
						class="mt-1 h-4 w-4"
					/>
					<span>
						<span class="block text-sm font-semibold" style="color: var(--color-text-primary);">Publik</span>
						<span class="block text-xs" style="color: var(--color-text-secondary);">
							Tampil di feed siswa tanpa identitas Anda. Percakapan tetap privat.
						</span>
					</span>
				</label>

				<label
					class="flex min-h-[44px] items-start gap-3 rounded-lg border p-3.5"
					style="
						border-color: {visibility === 'private' ? 'var(--color-primary)' : 'var(--color-border)'};
						background-color: {visibility === 'private' ? 'var(--color-primary-soft)' : 'var(--color-surface)'};
					"
				>
					<input
						type="radio"
						name="visibility"
						value="private"
						checked={visibility === 'private'}
						onchange={() => (visibility = 'private')}
						class="mt-1 h-4 w-4"
					/>
					<span>
						<span class="block text-sm font-semibold" style="color: var(--color-text-primary);">Private</span>
						<span class="block text-xs" style="color: var(--color-text-secondary);">
							Hanya Anda, admin, dan superadmin yang dapat melihat laporan ini.
						</span>
					</span>
				</label>
			</div>
		{/if}
	</fieldset>

	<div>
		<p class="field-label">
			Lampiran Foto (Opsional, maksimal {maxPhotos} foto, {maxMb} MB per foto)
		</p>
		<p class="field-hint mb-3">
			Format JPEG, PNG, atau WEBP. Server otomatis mengompres ke WEBP dan menghapus metadata EXIF/GPS.
		</p>

		<div class="flex flex-wrap gap-2">
			<label class={['btn-outline', totalPhotos >= maxPhotos && 'opacity-50']}>
				<Icon name="upload" size={16} />
				<span>Pilih dari Perangkat</span>
				<input
					type="file"
					accept="image/jpeg,image/png,image/webp"
					multiple
					class="sr-only"
					disabled={totalPhotos >= maxPhotos}
					onchange={handleFileInput}
				/>
			</label>
			<button
				type="button"
				class="btn-outline"
				disabled={totalPhotos >= maxPhotos}
				onclick={startCamera}
			>
				<Icon name="camera" size={16} />
				<span>Ambil Foto Kamera</span>
			</button>
		</div>

		{#if existingAttachments.length > 0 || newFiles.length > 0}
			<div class="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-5">
				{#each existingAttachments as att (att.id)}
					<div
						class="relative overflow-hidden rounded-lg border"
						style="border-color: {removedIds.includes(att.id) ? 'var(--color-danger)' : 'var(--color-border)'}; opacity: {removedIds.includes(att.id) ? 0.5 : 1};"
					>
						<img
							src={attachmentUrl(att.id, 'thumb')}
							alt="Foto laporan tersimpan"
							width={att.width}
							height={att.height}
							class="aspect-square w-full object-cover"
						/>
						<button
							type="button"
							onclick={() => toggleRemoveExisting(att.id)}
							aria-label={removedIds.includes(att.id) ? 'Batalkan hapus foto' : 'Hapus foto tersimpan'}
							class="absolute right-1.5 top-1.5 inline-flex h-8 items-center justify-center rounded-md px-2 text-xs font-semibold text-white"
							style="background-color: {removedIds.includes(att.id) ? 'var(--color-success-solid)' : 'var(--color-danger-solid)'};"
						>
							{removedIds.includes(att.id) ? 'Batal' : 'Hapus'}
						</button>
					</div>
				{/each}

				{#each newFiles as nf, idx (nf.previewUrl)}
					<div
						class="relative overflow-hidden rounded-lg border"
						style="border-color: var(--color-border);"
					>
						<img
							src={nf.previewUrl}
							alt="Pratinjau foto baru {idx + 1}"
							width={300}
							height={300}
							class="aspect-square w-full object-cover"
						/>
						<button
							type="button"
							onclick={() => removeNewFile(idx)}
							aria-label="Hapus foto baru {idx + 1}"
							class="absolute right-1.5 top-1.5 inline-flex h-8 w-8 items-center justify-center rounded-md text-white"
							style="background-color: var(--color-danger-solid);"
						>
							<Icon name="x" size={15} />
						</button>
					</div>
				{/each}
			</div>
		{/if}
	</div>

	<div class="flex flex-col-reverse gap-2 border-t pt-4 sm:flex-row sm:justify-end" style="border-color: var(--color-border);">
		<a href="/app/laporan" class="btn-outline">Batal</a>
		<button type="submit" class="btn-primary" disabled={submitting}>
			<span>{submitting ? 'Menyimpan...' : mode === 'edit' ? 'Simpan Perubahan' : 'Kirim Laporan'}</span>
		</button>
	</div>
</form>

{#if cameraOpen}
	<div
		class="fixed inset-0 z-50 flex items-center justify-center p-4"
		role="dialog"
		aria-modal="true"
		aria-label="Ambil foto dengan kamera"
		style="background-color: var(--color-scrim);"
	>
		<div
			class="w-full max-w-lg p-5"
			style="background-color: var(--color-surface); border: 1px solid var(--color-border); border-radius: var(--radius-dialog); box-shadow: var(--shadow-overlay);"
		>
			<div class="mb-3 flex items-center justify-between">
				<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">Kamera</h2>
				<button type="button" onclick={closeCamera} aria-label="Tutup kamera" class="btn-ghost">
					<Icon name="x" size={18} />
				</button>
			</div>
			{#if cameraError}
				<p class="rounded-lg border p-3 text-sm" style="background-color: var(--color-danger-soft); border-color: var(--color-danger); color: var(--color-danger-ink);">
					{cameraError}
				</p>
			{:else}
				<video
					bind:this={videoEl}
					autoplay
					playsinline
					muted
					class="aspect-video w-full rounded-lg bg-black object-cover"
				></video>
			{/if}
			<div class="mt-4 flex flex-wrap justify-end gap-2">
				<button type="button" class="btn-outline" onclick={flipCamera}>Ganti Kamera</button>
				<button type="button" class="btn-primary" disabled={Boolean(cameraError)} onclick={capturePhoto}>
					Ambil Foto
				</button>
			</div>
		</div>
	</div>
{/if}
