import { afterEach, describe, expect, it, vi } from 'vitest';
import { ApiError, apiFetch, attachmentUrl, buildQuery, setCsrfToken } from './api';

describe('api client helpers', () => {
	afterEach(() => {
		vi.restoreAllMocks();
		setCsrfToken('');
	});

	it('omits empty query params cleanly', () => {
		expect(buildQuery({ q: 'lampu', status: '', page: 2, overdue: undefined })).toBe(
			'?q=lampu&page=2'
		);
		expect(buildQuery({ status: '' })).toBe('');
	});

	it('builds safe encoded attachment URLs', () => {
		expect(attachmentUrl('123e4567', 'thumb')).toBe('/api/v1/attachments/123e4567?variant=thumb');
		expect(attachmentUrl('a/b', 'full')).toBe('/api/v1/attachments/a%2Fb?variant=full');
	});

	it('attaches X-CSRF-Token on mutating requests and parses ApiError JSON', async () => {
		setCsrfToken('abc123csrf');
		const fetchSpy = vi.spyOn(globalThis, 'fetch').mockResolvedValue(
			new Response(JSON.stringify({ code: 'VALIDATION_ERROR', message: 'Judul wajib diisi.' }), {
				status: 422,
				headers: { 'Content-Type': 'application/json' }
			})
		);

		await expect(
			apiFetch('/api/v1/reports', { method: 'POST', json: { title: '' } })
		).rejects.toThrow(ApiError);

		const call = fetchSpy.mock.calls[0];
		expect(call[0]).toBe('/api/v1/reports');
		const headers = call[1]?.headers as Headers;
		expect(headers.get('X-CSRF-Token')).toBe('abc123csrf');
		expect(headers.get('Content-Type')).toBe('application/json');
		expect(call[1]?.credentials).toBe('include');
	});

	it('skips X-CSRF-Token on login POST', async () => {
		setCsrfToken('stale-token');
		const fetchSpy = vi.spyOn(globalThis, 'fetch').mockResolvedValue(
			new Response(JSON.stringify({ user: { id: '1' }, csrf_token: 'new' }), {
				status: 200,
				headers: { 'Content-Type': 'application/json' }
			})
		);

		await apiFetch('/api/v1/auth/login', {
			method: 'POST',
			json: { username: 'budi', password: 'password123' }
		});
		const headers = fetchSpy.mock.calls[0][1]?.headers as Headers;
		expect(headers.get('X-CSRF-Token')).toBeNull();
	});
});
