export class ApiError extends Error {
	status: number;
	code: string;
	fields?: Record<string, string>;

	constructor(status: number, code: string, message: string, fields?: Record<string, string>) {
		super(message);
		this.name = 'ApiError';
		this.status = status;
		this.code = code;
		this.fields = fields;
	}
}

let inMemoryCsrf = '';

export function setCsrfToken(token: string) {
	inMemoryCsrf = token;
}

export function getCsrfToken(): string {
	if (inMemoryCsrf) return inMemoryCsrf;
	if (typeof document === 'undefined') return '';
	const match = document.cookie.match(/(?:^|;\s*)sch_csrf=([^;]+)/);
	return match ? decodeURIComponent(match[1]) : '';
}

export function buildQuery(params: Record<string, string | number | boolean | undefined | null>): string {
	const search = new URLSearchParams();
	for (const [k, v] of Object.entries(params)) {
		if (v !== undefined && v !== null && v !== '') {
			search.set(k, String(v));
		}
	}
	const qs = search.toString();
	return qs ? `?${qs}` : '';
}

export async function apiFetch<T>(
	path: string,
	options: RequestInit & { json?: unknown } = {}
): Promise<T> {
	const method = (options.method ?? 'GET').toUpperCase();
	const headers = new Headers(options.headers);

	let body = options.body;
	if (options.json !== undefined) {
		headers.set('Content-Type', 'application/json');
		body = JSON.stringify(options.json);
	}

	if (!['GET', 'HEAD', 'OPTIONS'].includes(method) && path !== '/api/v1/auth/login') {
		const csrf = getCsrfToken();
		if (csrf) {
			headers.set('X-CSRF-Token', csrf);
		}
	}

	const res = await fetch(path, {
		...options,
		method,
		headers,
		body,
		credentials: 'include'
	});

	if (!res.ok) {
		let code = 'HTTP_ERROR';
		let message = 'Terjadi kesalahan saat menghubungi server.';
		let fields: Record<string, string> | undefined;
		try {
			const data = await res.json();
			if (data?.code) code = data.code;
			if (data?.message) message = data.message;
			if (data?.fields) fields = data.fields;
		} catch {
			// Leave default localized error message.
		}
		throw new ApiError(res.status, code, message, fields);
	}

	if (res.status === 204) {
		return undefined as T;
	}
	return (await res.json()) as T;
}

export function attachmentUrl(id: string, variant: 'thumb' | 'full' = 'thumb'): string {
	return `/api/v1/attachments/${encodeURIComponent(id)}?variant=${variant}`;
}
