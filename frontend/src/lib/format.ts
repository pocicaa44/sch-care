import type { Priority, ReportStatus, Role, SlaSummary } from './types';

const dtfFull = new Intl.DateTimeFormat('id-ID', {
	timeZone: 'Asia/Jakarta',
	day: '2-digit',
	month: 'short',
	year: 'numeric',
	hour: '2-digit',
	minute: '2-digit'
});

const dtfDate = new Intl.DateTimeFormat('id-ID', {
	timeZone: 'Asia/Jakarta',
	day: '2-digit',
	month: 'short',
	year: 'numeric'
});

export function formatDateTime(iso: string | null | undefined): string {
	if (!iso) return '-';
	const d = new Date(iso);
	if (Number.isNaN(d.getTime())) return '-';
	return `${dtfFull.format(d)} WIB`;
}

export function formatDate(iso: string | null | undefined): string {
	if (!iso) return '-';
	const d = new Date(iso);
	if (Number.isNaN(d.getTime())) return '-';
	return dtfDate.format(d);
}

export function formatBytes(bytes: number | null | undefined): string {
	if (!bytes || bytes <= 0) return '-';
	if (bytes < 1024) return `${bytes} B`;
	if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
	return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function statusLabel(status: ReportStatus | string): string {
	switch (status) {
		case 'menunggu':
			return 'Menunggu';
		case 'ditinjau':
			return 'Ditinjau';
		case 'diproses':
			return 'Diproses';
		case 'selesai':
			return 'Selesai';
		case 'ditolak':
			return 'Ditolak';
		default:
			return status;
	}
}

export function priorityLabel(priority: Priority | string): string {
	switch (priority) {
		case 'rendah':
			return 'Rendah';
		case 'sedang':
			return 'Sedang';
		case 'tinggi':
			return 'Tinggi';
		case 'darurat':
			return 'Darurat';
		default:
			return priority;
	}
}

export function roleLabel(role: Role | string): string {
	switch (role) {
		case 'student':
			return 'Siswa';
		case 'admin':
			return 'Admin';
		case 'superadmin':
			return 'Superadmin';
		case 'system':
			return 'Sistem';
		default:
			return role;
	}
}

export function formatSlaLabel(sla: SlaSummary): string {
	if (sla.state === 'stopped') return 'SLA berhenti';
	if (sla.state === 'met') return 'Sesuai SLA';
	if (sla.state === 'breached') return 'Melewati SLA';

	const abs = Math.abs(sla.remaining_seconds);
	const days = Math.floor(abs / 86400);
	const hours = Math.floor((abs % 86400) / 3600);
	const mins = Math.floor((abs % 3600) / 60);

	const parts = days > 0 ? `${days}h ${hours}j` : hours > 0 ? `${hours}j ${mins}m` : `${Math.max(1, mins)}m`;
	if (sla.state === 'overdue') return `Overdue ${parts}`;
	if (sla.state === 'near_due') return `Sisa ${parts} (mepet)`;
	return `Sisa ${parts}`;
}

export function fieldLabel(field: string): string {
	const map: Record<string, string> = {
		report: 'Laporan',
		title: 'Judul',
		description: 'Deskripsi',
		category_id: 'Kategori',
		location_id: 'Lokasi',
		visibility: 'Visibilitas',
		status: 'Status',
		priority: 'Prioritas',
		sla_due_at: 'Tenggat SLA',
		rejection_reason: 'Alasan Penolakan',
		primary_report_id: 'Laporan Utama (Duplikat)',
		resolution_confirmation: 'Konfirmasi Penyelesaian',
		deleted_by_student_at: 'Soft Delete Siswa'
	};
	return map[field] ?? field;
}

export function safeInternalPath(link: string | null | undefined): string {
	if (!link) return '/app/notifikasi';
	if (link.startsWith('/app/') && !link.startsWith('//')) return link;
	return '/app/notifikasi';
}
