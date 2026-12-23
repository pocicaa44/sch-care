<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { apiFetch, attachmentUrl } from '$lib/api';
	import { appState } from '$lib/auth.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import Icon from '$lib/components/Icon.svelte';
	import Lightbox from '$lib/components/Lightbox.svelte';
	import StateView from '$lib/components/StateView.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import { fieldLabel, formatDateTime, priorityLabel, roleLabel, statusLabel } from '$lib/format';
	import type { AttachmentDto, Priority, ReportDetailResponse } from '$lib/types';

	const reportId = $derived(page.params.id ?? '');
	let loading = $state(true);
	let error = $state('');
	let report = $state<ReportDetailResponse | null>(null);

	// Lightbox state
	let lightboxImages = $state<AttachmentDto[]>([]);
	let lightboxIndex = $state<number | null>(null);

	// Confirm dialogs
	let deleteOpen = $state(false);
	let confirmResOpen = $state(false);
	let busyAction = $state(false);

	// Message / reply state
	let msgBody = $state('');
	let msgInfoRequest = $state(false);
	let msgFiles = $state<File[]>([]);
	let msgError = $state('');
	let sendingMsg = $state(false);

	// Objection state
	let objReason = $state('');
	let objError = $state('');
	let sendingObj = $state(false);

	// Admin actions state
	let rejectReason = $state('');
	let showReject = $state(false);
	let showResolve = $state(false);
	let resolveNote = $state('');
	let noPhotoReason = $state('');
	let resolveFiles = $state<File[]>([]);
	let showDup = $state(false);
	let primaryReportId = $state('');
	let dupNote = $state('');
	let selectedPriority = $state<Priority>('sedang');
	let adminError = $state('');

	async function loadDetail(id: string) {
		if (!id) return;
		loading = true;
		error = '';
		try {
			const res = await apiFetch<ReportDetailResponse>(`/api/v1/reports/${id}`);
			report = res;
			selectedPriority = res.priority;
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			error = eObj?.message ?? 'Laporan tidak ditemukan atau Anda tidak memiliki akses.';
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		void loadDetail(reportId);
	});

	function openLightbox(imgs: AttachmentDto[], idx: number) {
		lightboxImages = imgs;
		lightboxIndex = idx;
	}

	async function handleDelete() {
		busyAction = true;
		try {
			await apiFetch(`/api/v1/reports/${reportId}`, { method: 'DELETE' });
			appState.pushToast('success', 'Laporan dihapus dari daftar Anda.');
			deleteOpen = false;
			await goto('/app/laporan');
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			appState.pushToast('error', eObj?.message ?? 'Gagal menghapus laporan.');
		} finally {
			busyAction = false;
		}
	}

	async function handleConfirmResolution() {
		busyAction = true;
		try {
			await apiFetch(`/api/v1/reports/${reportId}/confirm`, { method: 'POST' });
			appState.pushToast('success', 'Penyelesaian laporan dikonfirmasi.');
			confirmResOpen = false;
			await loadDetail(reportId);
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			appState.pushToast('error', eObj?.message ?? 'Gagal mengonfirmasi penyelesaian.');
		} finally {
			busyAction = false;
		}
	}

	async function submitMessage(e: SubmitEvent) {
		e.preventDefault();
		msgError = '';
		if (msgBody.trim().length < 2) {
			msgError = 'Pesan wajib diisi.';
			return;
		}
		const fd = new FormData();
		fd.append('body', msgBody.trim());
		if (report?.permissions.can_manage && msgInfoRequest) {
			fd.append('is_info_request', 'true');
		}
		for (const f of msgFiles) fd.append('attachments', f);

		sendingMsg = true;
		try {
			await apiFetch(`/api/v1/reports/${reportId}/messages`, { method: 'POST', body: fd });
			msgBody = '';
			msgInfoRequest = false;
			msgFiles = [];
			appState.pushToast('success', 'Pesan terkirim.');
			await loadDetail(reportId);
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			msgError = eObj?.message ?? 'Gagal mengirim pesan.';
		} finally {
			sendingMsg = false;
		}
	}

	async function submitObjection(kind: 'resolution' | 'rejection') {
		objError = '';
		if (objReason.trim().length < 5) {
			objError = 'Alasan keberatan minimal 5 karakter.';
			return;
		}
		sendingObj = true;
		try {
			const res = await apiFetch<{ message: string }>(`/api/v1/reports/${reportId}/objections`, {
				method: 'POST',
				json: { objection_type: kind, reason: objReason.trim() }
			});
			objReason = '';
			appState.pushToast('success', res.message);
			await loadDetail(reportId);
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			objError = eObj?.message ?? 'Gagal mengajukan keberatan.';
		} finally {
			sendingObj = false;
		}
	}

	async function transitionStatus(next: 'ditinjau' | 'diproses') {
		adminError = '';
		busyAction = true;
		try {
			const res = await apiFetch<{ message: string }>(`/api/v1/admin/reports/${reportId}/status`, {
				method: 'POST',
				json: { status: next }
			});
			appState.pushToast('success', res.message);
			await loadDetail(reportId);
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			adminError = eObj?.message ?? 'Gagal memperbarui status.';
		} finally {
			busyAction = false;
		}
	}

	async function updatePriority() {
		adminError = '';
		busyAction = true;
		try {
			const res = await apiFetch<{ message: string }>(`/api/v1/admin/reports/${reportId}/priority`, {
				method: 'POST',
				json: { priority: selectedPriority }
			});
			appState.pushToast('success', res.message);
			await loadDetail(reportId);
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			adminError = eObj?.message ?? 'Gagal mengubah prioritas.';
		} finally {
			busyAction = false;
		}
	}

	async function submitReject(e: SubmitEvent) {
		e.preventDefault();
		adminError = '';
		if (rejectReason.trim().length < 5) {
			adminError = 'Alasan penolakan minimal 5 karakter.';
			return;
		}
		busyAction = true;
		try {
			const res = await apiFetch<{ message: string }>(`/api/v1/admin/reports/${reportId}/reject`, {
				method: 'POST',
				json: { reason: rejectReason.trim() }
			});
			showReject = false;
			rejectReason = '';
			appState.pushToast('success', res.message);
			await loadDetail(reportId);
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			adminError = eObj?.message ?? 'Gagal menolak laporan.';
		} finally {
			busyAction = false;
		}
	}

	async function submitResolve(e: SubmitEvent) {
		e.preventDefault();
		adminError = '';
		if (resolveFiles.length === 0 && noPhotoReason.trim().length < 3) {
			adminError = 'Unggah minimal satu foto bukti atau isi alasan jika foto tidak memungkinkan.';
			return;
		}
		const fd = new FormData();
		if (resolveNote.trim()) fd.append('note', resolveNote.trim());
		if (noPhotoReason.trim()) fd.append('no_photo_reason', noPhotoReason.trim());
		for (const f of resolveFiles) fd.append('photos', f);

		busyAction = true;
		try {
			const res = await apiFetch<{ message: string }>(`/api/v1/admin/reports/${reportId}/resolve`, {
				method: 'POST',
				body: fd
			});
			showResolve = false;
			resolveNote = '';
			noPhotoReason = '';
			resolveFiles = [];
			appState.pushToast('success', res.message);
			await loadDetail(reportId);
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			adminError = eObj?.message ?? 'Gagal menyelesaikan laporan.';
		} finally {
			busyAction = false;
		}
	}

	async function submitDuplicate(e: SubmitEvent) {
		e.preventDefault();
		adminError = '';
		if (!primaryReportId.trim()) {
			adminError = 'Masukkan ID laporan utama.';
			return;
		}
		busyAction = true;
		try {
			const res = await apiFetch<{ message: string }>(`/api/v1/admin/reports/${reportId}/duplicate`, {
				method: 'POST',
				json: { primary_report_id: primaryReportId.trim(), note: dupNote.trim() || null }
			});
			showDup = false;
			primaryReportId = '';
			dupNote = '';
			appState.pushToast('success', res.message);
			await loadDetail(reportId);
		} catch (err: unknown) {
			const eObj = err as { message?: string };
			adminError = eObj?.message ?? 'Gagal menandai laporan sebagai duplikat.';
		} finally {
			busyAction = false;
		}
	}
</script>

<svelte:head>
	<title>{report ? report.title : 'Detail Laporan'} | {appState.branding.app_name}</title>
</svelte:head>

<div class="mx-auto max-w-6xl space-y-5">
	<div>
		<a
			href={appState.user?.role === 'student' ? (report?.is_owner ? '/app/laporan' : '/app/feed') : '/app/admin/laporan'}
			class="inline-flex min-h-[36px] items-center gap-1.5 text-sm font-medium hover:underline"
			style="color: var(--color-text-secondary);"
		>
			<Icon name="chevron-left" size={16} />
			<span>Kembali ke daftar laporan</span>
		</a>
	</div>

	{#if loading}
		<StateView mode="loading" title="Memuat detail laporan..." rows={6} />
	{:else if error || !report}
		<StateView
			mode="error"
			title="Laporan tidak dapat ditampilkan"
			description={error}
			actionLabel="Muat ulang"
			onAction={() => loadDetail(reportId)}
		/>
	{:else}
		<div class="grid grid-cols-1 gap-5 lg:grid-cols-3">
			<!-- Primary detail column -->
			<div class="space-y-5 lg:col-span-2">
				<article class="card p-5 sm:p-6">
					<div class="flex flex-wrap items-center gap-2">
						<StatusBadge kind="status" value={report.status} />
						<StatusBadge kind="priority" value={report.priority} />
						<StatusBadge kind="visibility" value={report.visibility} />
						{#if report.category_is_sensitive}
							<StatusBadge kind="sensitive" />
						{/if}
						{#if report.is_duplicate}
							<StatusBadge kind="duplicate" />
						{/if}
						<StatusBadge kind="sla" sla={report.sla} />
					</div>

					<h1 class="mt-4 text-xl font-bold leading-snug sm:text-2xl" style="color: var(--color-text-primary);">
						{report.title}
					</h1>

					<dl class="mt-3 flex flex-wrap gap-x-5 gap-y-2 text-xs" style="color: var(--color-text-secondary);">
						<div><dt class="inline font-medium">Kategori:</dt> <dd class="inline">{report.category_name}</dd></div>
						<div><dt class="inline font-medium">Lokasi:</dt> <dd class="inline">{report.location_name}</dd></div>
						<div><dt class="inline font-medium">Dibuat:</dt> <dd class="inline tabular-nums">{formatDateTime(report.created_at)}</dd></div>
						<div><dt class="inline font-medium">Tenggat SLA:</dt> <dd class="inline tabular-nums">{formatDateTime(report.sla_due_at)}</dd></div>
					</dl>

					<p class="mt-5 whitespace-pre-line text-sm leading-relaxed" style="color: var(--color-text-primary);">
						{report.description}
					</p>

					{#if report.is_duplicate && report.primary_report_id}
						<div class="mt-4 rounded-lg border p-3 text-sm" style="background-color: var(--color-surface-elevated); border-color: var(--color-border);">
							Laporan ini ditandai sebagai duplikat dari
							<a href="/app/laporan/{report.primary_report_id}" class="font-semibold underline" style="color: var(--color-primary);">
								laporan utama
							</a>.
						</div>
					{/if}

					{#if report.rejection_reason && report.status === 'ditolak'}
						<div class="mt-4 rounded-lg border p-3.5 text-sm" style="background-color: var(--color-danger-soft); border-color: var(--color-danger); color: var(--color-danger-ink);">
							<p class="font-semibold">Alasan Penolakan</p>
							<p class="mt-1 whitespace-pre-line">{report.rejection_reason}</p>
						</div>
					{/if}

					{#if report.attachments.length > 0}
						<div class="mt-6">
							<h2 class="text-sm font-semibold" style="color: var(--color-text-primary);">
								Foto Bukti Awal ({report.attachments.length})
							</h2>
							<div class="mt-2.5 grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-5">
								{#each report.attachments as att, idx (att.id)}
									<button
										type="button"
										onclick={() => openLightbox(report!.attachments, idx)}
										aria-label="Perbesar foto bukti {idx + 1}"
										class="overflow-hidden rounded-lg border"
										style="border-color: var(--color-border);"
									>
										<img
											src={attachmentUrl(att.id, 'thumb')}
											alt="Foto bukti laporan {idx + 1}"
											width={att.width}
											height={att.height}
											loading="lazy"
											class="aspect-square w-full object-cover"
										/>
									</button>
								{/each}
							</div>
						</div>
					{/if}

					{#if report.permissions.can_edit || report.permissions.can_delete}
						<div class="mt-6 flex flex-wrap gap-2 border-t pt-4" style="border-color: var(--color-border);">
							{#if report.permissions.can_edit}
								<a href="/app/laporan/{report.id}/edit" class="btn-outline">
									<Icon name="edit" size={16} />
									<span>Edit Laporan</span>
								</a>
							{/if}
							{#if report.permissions.can_delete}
								<button type="button" class="btn-danger" onclick={() => (deleteOpen = true)}>
									<Icon name="trash" size={16} />
									<span>Hapus Laporan</span>
								</button>
							{/if}
						</div>
					{/if}
				</article>

				<!-- Resolution evidence (owner + staff only) -->
				{#if report.resolutions.length > 0}
					<section class="card p-5 sm:p-6">
						<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">
							Bukti Penyelesaian
						</h2>
						<div class="mt-4 space-y-4">
							{#each report.resolutions as res (res.id)}
								<div class="border-t pt-4 first:border-t-0 first:pt-0" style="border-color: var(--color-border);">
									<div class="flex flex-wrap items-center justify-between gap-2 text-xs">
										<span class="font-semibold" style="color: var(--color-text-primary);">
											Status konfirmasi:
											{res.confirmation_status === 'pending'
												? 'Menunggu konfirmasi siswa'
												: res.confirmation_status === 'confirmed_manual'
													? 'Dikonfirmasi manual'
													: res.confirmation_status === 'confirmed_auto'
														? 'Dikonfirmasi otomatis'
														: 'Diajukan keberatan'}
										</span>
										<span class="tabular-nums" style="color: var(--color-text-secondary);">
											Batas keberatan: {formatDateTime(res.confirmation_deadline)}
										</span>
									</div>
									{#if res.note}
										<p class="mt-2 whitespace-pre-line text-sm" style="color: var(--color-text-primary);">{res.note}</p>
									{/if}
									{#if res.no_photo_reason}
										<p class="mt-2 text-sm" style="color: var(--color-text-secondary);">
											<strong>Alasan tanpa foto:</strong> {res.no_photo_reason}
										</p>
									{/if}
									{#if res.attachments.length > 0}
										<div class="mt-3 grid grid-cols-2 gap-3 sm:grid-cols-4">
											{#each res.attachments as att, idx (att.id)}
												<button
													type="button"
													onclick={() => openLightbox(res.attachments, idx)}
													aria-label="Perbesar bukti penyelesaian {idx + 1}"
													class="overflow-hidden rounded-lg border"
													style="border-color: var(--color-border);"
												>
													<img
														src={attachmentUrl(att.id, 'thumb')}
														alt="Foto bukti penyelesaian {idx + 1}"
														width={att.width}
														height={att.height}
														loading="lazy"
														class="aspect-square w-full object-cover"
													/>
												</button>
											{/each}
										</div>
									{/if}
								</div>
							{/each}
						</div>

						{#if report.permissions.can_confirm_resolution || report.permissions.can_object_resolution}
							<div class="mt-5 space-y-3 border-t pt-4" style="border-color: var(--color-border);">
								<p class="text-sm font-medium" style="color: var(--color-text-primary);">
									Apakah masalah ini sudah benar-benar selesai?
								</p>
								<div class="flex flex-wrap gap-2">
									<button type="button" class="btn-primary" onclick={() => (confirmResOpen = true)}>
										<Icon name="check" size={16} />
										<span>Konfirmasi Selesai</span>
									</button>
								</div>
								<div class="space-y-2 pt-2">
									<label for="obj-res-reason" class="field-label">Atau ajukan keberatan penyelesaian (wajib alasan)</label>
									<textarea id="obj-res-reason" rows={2} bind:value={objReason} placeholder="Jelaskan mengapa masalah belum selesai..." class="field-input"></textarea>
									{#if objError}<p class="field-error">{objError}</p>{/if}
									<button type="button" class="btn-outline" disabled={sendingObj} onclick={() => submitObjection('resolution')}>
										{sendingObj ? 'Mengirim...' : 'Ajukan Keberatan Penyelesaian'}
									</button>
								</div>
							</div>
						{/if}
					</section>
				{/if}

				<!-- Rejection objection (owner only) -->
				{#if report.permissions.can_object_rejection}
					<section class="card space-y-3 p-5 sm:p-6">
						<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">
							Ajukan Keberatan atas Penolakan
						</h2>
						<p class="text-sm" style="color: var(--color-text-secondary);">
							Jika Anda merasa laporan ini perlu ditinjau kembali, sertakan alasan yang jelas. Status akan kembali ke Ditinjau.
						</p>
						<label for="obj-rej-reason" class="field-label">Alasan Keberatan</label>
						<textarea id="obj-rej-reason" rows={3} bind:value={objReason} placeholder="Jelaskan alasan atau informasi pendukung..." class="field-input"></textarea>
						{#if objError}<p class="field-error">{objError}</p>{/if}
						<button type="button" class="btn-primary" disabled={sendingObj} onclick={() => submitObjection('rejection')}>
							{sendingObj ? 'Mengirim...' : 'Kirim Keberatan Penolakan'}
						</button>
					</section>
				{/if}

				<!-- Private two-way thread (visible ONLY to owner & staff) -->
				{#if report.is_owner || report.permissions.can_manage}
					<section class="card p-5 sm:p-6">
						<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">
							Komunikasi Privat Laporan
						</h2>
						<p class="mt-1 text-xs" style="color: var(--color-text-secondary);">
							Hanya dapat dilihat oleh pelapor, admin, dan superadmin. Tidak ditampilkan di feed publik.
						</p>

						{#if report.messages.length === 0}
							<p class="mt-4 rounded-lg border p-4 text-sm" style="background-color: var(--color-surface-elevated); border-color: var(--color-border); color: var(--color-text-secondary);">
								{report.permissions.can_manage
									? 'Belum ada tanggapan. Kirim pesan pertama untuk memulai komunikasi atau meminta informasi tambahan.'
									: 'Belum ada tanggapan dari admin. Anda dapat membalas setelah admin mengirim pesan pertama.'}
							</p>
						{:else}
							<div class="mt-4 space-y-3">
								{#each report.messages as m (m.id)}
									<div
										class="rounded-lg border p-3.5"
										style="
											border-color: var(--color-border);
											background-color: {m.sender_role === 'student' ? 'var(--color-surface)' : 'var(--color-primary-soft)'};
										"
									>
										<div class="flex flex-wrap items-center justify-between gap-2 text-xs">
											<span class="font-semibold" style="color: var(--color-text-primary);">
												{m.sender_label}
												{#if m.is_info_request}
													<span class="ml-1.5 rounded px-1.5 py-0.5 text-[11px]" style="background-color: var(--color-warning-soft); color: var(--color-warning-ink);">
														Permintaan Info
													</span>
												{/if}
											</span>
											<span class="tabular-nums" style="color: var(--color-text-secondary);">
												{formatDateTime(m.created_at)}
											</span>
										</div>
										<p class="mt-2 whitespace-pre-line text-sm" style="color: var(--color-text-primary);">{m.body}</p>
										{#if m.attachments.length > 0}
											<div class="mt-2.5 flex flex-wrap gap-2">
												{#each m.attachments as att, idx (att.id)}
													<button
														type="button"
														onclick={() => openLightbox(m.attachments, idx)}
														aria-label="Perbesar lampiran pesan {idx + 1}"
														class="overflow-hidden rounded-md border"
														style="border-color: var(--color-border);"
													>
														<img src={attachmentUrl(att.id, 'thumb')} alt="Lampiran pesan" width="96" height="96" class="h-20 w-20 object-cover" />
													</button>
												{/each}
											</div>
										{/if}
									</div>
								{/each}
							</div>
						{/if}

						{#if report.permissions.can_reply}
							<form class="mt-5 space-y-3 border-t pt-4" style="border-color: var(--color-border);" onsubmit={submitMessage}>
								<label for="msg-body" class="field-label">
									{report.permissions.can_manage ? 'Kirim Tanggapan / Permintaan Info' : 'Balas Tanggapan Admin'}
								</label>
								<textarea id="msg-body" rows={3} bind:value={msgBody} placeholder="Tulis pesan Anda..." class="field-input" required></textarea>
								{#if msgError}<p class="field-error">{msgError}</p>{/if}
								<div class="flex flex-wrap items-center justify-between gap-3">
									<div class="flex flex-wrap items-center gap-3">
										{#if report.permissions.can_manage}
											<label class="inline-flex min-h-[36px] items-center gap-2 text-xs" style="color: var(--color-text-primary);">
												<input type="checkbox" bind:checked={msgInfoRequest} class="h-4 w-4" />
												<span>Tandai sebagai permintaan informasi tambahan</span>
											</label>
										{/if}
										<label class="btn-outline !min-h-[38px] !px-3 text-xs">
											<Icon name="upload" size={14} />
											<span>{msgFiles.length > 0 ? `${msgFiles.length} foto dipilih` : 'Lampirkan foto'}</span>
											<input
												type="file"
												accept="image/jpeg,image/png,image/webp"
												multiple
												class="sr-only"
												onchange={(e) => {
													const list = (e.currentTarget as HTMLInputElement).files;
													msgFiles = list ? Array.from(list).slice(0, 5) : [];
												}}
											/>
										</label>
									</div>
									<button type="submit" class="btn-primary" disabled={sendingMsg}>
										<Icon name="send" size={15} />
										<span>{sendingMsg ? 'Mengirim...' : 'Kirim Pesan'}</span>
									</button>
								</div>
							</form>
						{/if}
					</section>
				{/if}

				<!-- Objections history -->
				{#if report.objections.length > 0}
					<section class="card p-5 sm:p-6">
						<h2 class="text-base font-semibold" style="color: var(--color-text-primary);">Riwayat Keberatan</h2>
						<ul class="mt-3 space-y-3">
							{#each report.objections as obj (obj.id)}
								<li class="rounded-lg border p-3 text-sm" style="border-color: var(--color-border);">
									<div class="flex flex-wrap justify-between gap-2 text-xs">
										<span class="font-semibold" style="color: var(--color-text-primary);">
											{obj.objection_type === 'resolution' ? 'Keberatan Penyelesaian' : 'Keberatan Penolakan'}
											({obj.status === 'open' ? 'Sedang ditinjau' : 'Telah ditinjau'})
										</span>
										<span class="tabular-nums" style="color: var(--color-text-secondary);">{formatDateTime(obj.created_at)}</span>
									</div>
									<p class="mt-1.5 whitespace-pre-line" style="color: var(--color-text-primary);">{obj.reason}</p>
								</li>
							{/each}
						</ul>
					</section>
				{/if}
			</div>

			<!-- Right column: Admin actions, reporter info, timelines -->
			<aside class="space-y-5">
				{#if report.reporter_name}
					<section class="card p-5">
						<h2 class="text-sm font-semibold" style="color: var(--color-text-primary);">Identitas Pelapor</h2>
						<p class="mt-2 text-sm font-medium" style="color: var(--color-text-primary);">{report.reporter_name}</p>
						<p class="text-xs" style="color: var(--color-text-secondary);">@{report.reporter_username}</p>
						{#if report.is_deleted_by_student}
							<p class="mt-2 rounded px-2 py-1 text-xs font-medium" style="background-color: var(--color-warning-soft); color: var(--color-warning-ink);">
								Laporan telah di-soft-delete oleh siswa (data tetap disimpan).
							</p>
						{/if}
					</section>
				{/if}

				{#if report.permissions.can_manage}
					<section class="card space-y-4 p-5">
						<h2 class="text-sm font-semibold" style="color: var(--color-text-primary);">Panel Tindakan Admin</h2>
						{#if adminError}
							<p class="rounded-lg border p-2.5 text-xs" role="alert" style="background-color: var(--color-danger-soft); border-color: var(--color-danger); color: var(--color-danger-ink);">
								{adminError}
							</p>
						{/if}

						<div>
							<label for="adm-prio" class="field-label">Prioritas &amp; SLA</label>
							<div class="flex gap-2">
								<select id="adm-prio" bind:value={selectedPriority} class="field-input">
									<option value="rendah">Rendah</option>
									<option value="sedang">Sedang</option>
									<option value="tinggi">Tinggi</option>
									<option value="darurat">Darurat</option>
								</select>
								<button type="button" class="btn-outline shrink-0" disabled={busyAction || selectedPriority === report.priority} onclick={updatePriority}>
									Simpan
								</button>
							</div>
						</div>

						<div class="space-y-2 border-t pt-3" style="border-color: var(--color-border);">
							<p class="text-xs font-medium" style="color: var(--color-text-secondary);">Ubah Status</p>
							{#if report.status === 'menunggu'}
								<button type="button" class="btn-outline w-full" disabled={busyAction} onclick={() => transitionStatus('ditinjau')}>
									Tandai Ditinjau
								</button>
							{/if}
							{#if report.status === 'menunggu' || report.status === 'ditinjau'}
								<button type="button" class="btn-outline w-full" disabled={busyAction} onclick={() => transitionStatus('diproses')}>
									Mulai Proses
								</button>
							{/if}
							{#if report.status === 'ditinjau' || report.status === 'diproses'}
								<button type="button" class="btn-primary w-full" onclick={() => { showResolve = !showResolve; showReject = false; }}>
									Selesaikan Laporan
								</button>
							{/if}
							{#if report.status === 'menunggu' || report.status === 'ditinjau' || report.status === 'diproses'}
								<button type="button" class="btn-danger w-full" onclick={() => { showReject = !showReject; showResolve = false; }}>
									Tolak Laporan
								</button>
							{/if}
						</div>

						{#if showResolve}
							<form class="space-y-3 rounded-lg border p-3" style="border-color: var(--color-border);" onsubmit={submitResolve}>
								<p class="text-xs font-semibold" style="color: var(--color-text-primary);">Selesaikan dengan Bukti</p>
								<div>
									<label for="res-note" class="field-label">Catatan Penyelesaian (Opsional)</label>
									<textarea id="res-note" rows={2} bind:value={resolveNote} class="field-input"></textarea>
								</div>
								<div>
									<label for="res-photos" class="field-label">Foto Bukti</label>
									<input
										id="res-photos"
										type="file"
										accept="image/jpeg,image/png,image/webp"
										multiple
										class="field-input !py-2 text-xs"
										onchange={(e) => {
											const list = (e.currentTarget as HTMLInputElement).files;
											resolveFiles = list ? Array.from(list).slice(0, 5) : [];
										}}
									/>
								</div>
								<div>
									<label for="res-nophoto" class="field-label">Alasan jika tanpa foto</label>
									<textarea id="res-nophoto" rows={2} bind:value={noPhotoReason} placeholder="Wajib diisi jika tidak melampirkan foto..." class="field-input"></textarea>
								</div>
								<button type="submit" class="btn-primary w-full" disabled={busyAction}>
									{busyAction ? 'Menyimpan...' : 'Simpan Penyelesaian'}
								</button>
							</form>
						{/if}

						{#if showReject}
							<form class="space-y-3 rounded-lg border p-3" style="border-color: var(--color-danger);" onsubmit={submitReject}>
								<label for="rej-reason" class="field-label">Alasan Penolakan (Wajib)</label>
								<textarea id="rej-reason" rows={3} bind:value={rejectReason} placeholder="Jelaskan alasan penolakan yang dapat dilihat pelapor..." class="field-input" required></textarea>
								<button type="submit" class="btn-danger w-full" disabled={busyAction}>
									{busyAction ? 'Menyimpan...' : 'Konfirmasi Penolakan'}
								</button>
							</form>
						{/if}

						<div class="border-t pt-3" style="border-color: var(--color-border);">
							<button type="button" class="btn-ghost w-full justify-start text-xs" onclick={() => (showDup = !showDup)}>
								<Icon name="copy" size={14} />
								<span>Tandai sebagai Duplikat</span>
							</button>
							{#if showDup}
								<form class="mt-2 space-y-2 rounded-lg border p-3" style="border-color: var(--color-border);" onsubmit={submitDuplicate}>
									<label for="dup-primary" class="field-label">ID Laporan Utama (UUID)</label>
									<input id="dup-primary" type="text" bind:value={primaryReportId} placeholder="UUID laporan utama" class="field-input text-xs" required />
									<label for="dup-note" class="field-label">Catatan (Opsional)</label>
									<input id="dup-note" type="text" bind:value={dupNote} class="field-input text-xs" />
									<button type="submit" class="btn-outline w-full" disabled={busyAction}>Simpan Duplikat</button>
								</form>
							{/if}
						</div>

						<p class="text-[11px]" style="color: var(--color-text-secondary);">
							Sesuai kebijakan SCH Care, admin dan superadmin tidak menghapus laporan dari dashboard.
						</p>
					</section>
				{/if}

				<section class="card p-5">
					<h2 class="text-sm font-semibold" style="color: var(--color-text-primary);">Riwayat Status</h2>
					<ol class="mt-3 space-y-3">
						{#each report.status_history as h (h.id)}
							<li class="border-l-2 pl-3 text-xs" style="border-color: var(--color-border-strong);">
								<p class="font-semibold" style="color: var(--color-text-primary);">
									{statusLabel(h.new_status)}
								</p>
								<p class="tabular-nums" style="color: var(--color-text-secondary);">
									{roleLabel(h.actor_role)} · {formatDateTime(h.created_at)}
								</p>
								{#if h.public_note}
									<p class="mt-1" style="color: var(--color-text-primary);">{h.public_note}</p>
								{/if}
								{#if h.reason}
									<p class="mt-1 italic" style="color: var(--color-text-secondary);">Alasan: {h.reason}</p>
								{/if}
							</li>
						{/each}
					</ol>
				</section>

				{#if report.change_history.length > 0}
					<section class="card p-5">
						<h2 class="text-sm font-semibold" style="color: var(--color-text-primary);">Riwayat Perubahan Data</h2>
						<ul class="mt-3 space-y-2 text-xs">
							{#each report.change_history.slice(0, 12) as ch (ch.id)}
								<li class="border-b pb-2 last:border-b-0" style="border-color: var(--color-border);">
									<span class="font-medium" style="color: var(--color-text-primary);">{fieldLabel(ch.field_name)}</span>
									<span class="block tabular-nums" style="color: var(--color-text-secondary);">
										{roleLabel(ch.actor_role)} · {formatDateTime(ch.created_at)}
									</span>
								</li>
							{/each}
						</ul>
					</section>
				{/if}
			</aside>
		</div>
	{/if}
</div>

<ConfirmDialog
	bind:open={deleteOpen}
	title="Hapus laporan dari daftar Anda?"
	description="Penghapusan menggunakan soft delete. Laporan tidak lagi tampil di daftar Anda, tetapi riwayat dan data statistik tetap disimpan sekolah."
	confirmLabel="Hapus Laporan"
	destructive={true}
	busy={busyAction}
	onConfirm={handleDelete}
/>

<ConfirmDialog
	bind:open={confirmResOpen}
	title="Konfirmasi penyelesaian laporan?"
	description="Laporan akan tetap berstatus Selesai dan terkonfirmasi. Jika muncul masalah baru di kemudian hari, Anda dapat membuat laporan baru."
	confirmLabel="Konfirmasi Selesai"
	busy={busyAction}
	onConfirm={handleConfirmResolution}
/>

<Lightbox images={lightboxImages} bind:index={lightboxIndex} />
