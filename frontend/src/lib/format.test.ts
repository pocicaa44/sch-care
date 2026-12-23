import { describe, expect, it } from 'vitest';
import {
	fieldLabel,
	formatBytes,
	formatSlaLabel,
	priorityLabel,
	roleLabel,
	safeInternalPath,
	statusLabel
} from './format';

describe('format helpers', () => {
	it('maps Indonesian status, priority, and role labels accurately', () => {
		expect(statusLabel('menunggu')).toBe('Menunggu');
		expect(statusLabel('ditinjau')).toBe('Ditinjau');
		expect(statusLabel('diproses')).toBe('Diproses');
		expect(statusLabel('selesai')).toBe('Selesai');
		expect(statusLabel('ditolak')).toBe('Ditolak');
		expect(priorityLabel('darurat')).toBe('Darurat');
		expect(priorityLabel('sedang')).toBe('Sedang');
		expect(roleLabel('student')).toBe('Siswa');
		expect(roleLabel('superadmin')).toBe('Superadmin');
	});

	it('formats SLA remaining and overdue states', () => {
		expect(
			formatSlaLabel({
				state: 'overdue',
				is_overdue: true,
				is_near_due: false,
				remaining_seconds: -9000
			})
		).toContain('Overdue');
		expect(
			formatSlaLabel({
				state: 'met',
				is_overdue: false,
				is_near_due: false,
				remaining_seconds: 3600
			})
		).toBe('Sesuai SLA');
		expect(
			formatSlaLabel({
				state: 'stopped',
				is_overdue: false,
				is_near_due: false,
				remaining_seconds: 0
			})
		).toBe('SLA berhenti');
	});

	it('formats byte sizes and change-history labels', () => {
		expect(formatBytes(null)).toBe('-');
		expect(formatBytes(512)).toBe('512 B');
		expect(formatBytes(2048)).toBe('2.0 KB');
		expect(fieldLabel('primary_report_id')).toBe('Laporan Utama (Duplikat)');
	});

	it('blocks unsafe external redirect links in notifications', () => {
		expect(safeInternalPath('/app/laporan/abc')).toBe('/app/laporan/abc');
		expect(safeInternalPath('https://evil.example')).toBe('/app/notifikasi');
		expect(safeInternalPath('//evil.example')).toBe('/app/notifikasi');
		expect(safeInternalPath('javascript:alert(1)')).toBe('/app/notifikasi');
	});
});
