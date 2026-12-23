<script lang="ts">
	import Icon, { type IconName } from './Icon.svelte';
	import { formatSlaLabel, priorityLabel, statusLabel } from '$lib/format';
	import type { Priority, ReportStatus, SlaSummary, Visibility } from '$lib/types';

	let {
		kind,
		value,
		sla
	}: {
		kind: 'status' | 'priority' | 'visibility' | 'sla' | 'duplicate' | 'sensitive' | 'neutral';
		value?: string;
		sla?: SlaSummary;
	} = $props();

	const meta = $derived.by((): { label: string; bg: string; fg: string; icon: IconName } => {
		if (kind === 'status') {
			const s = value as ReportStatus;
			switch (s) {
				case 'menunggu':
					return { label: statusLabel(s), bg: 'var(--color-warning-soft)', fg: 'var(--color-warning-ink)', icon: 'clock' };
				case 'ditinjau':
					return { label: statusLabel(s), bg: 'var(--color-info-soft)', fg: 'var(--color-info-ink)', icon: 'eye' };
				case 'diproses':
					return { label: statusLabel(s), bg: 'var(--color-primary-soft)', fg: 'var(--color-primary-ink)', icon: 'refresh' };
				case 'selesai':
					return { label: statusLabel(s), bg: 'var(--color-success-soft)', fg: 'var(--color-success-ink)', icon: 'check' };
				case 'ditolak':
					return { label: statusLabel(s), bg: 'var(--color-danger-soft)', fg: 'var(--color-danger-ink)', icon: 'ban' };
			}
		}
		if (kind === 'priority') {
			const p = value as Priority;
			switch (p) {
				case 'darurat':
					return { label: priorityLabel(p), bg: 'var(--color-danger-soft)', fg: 'var(--color-danger-ink)', icon: 'alert' };
				case 'tinggi':
					return { label: priorityLabel(p), bg: 'var(--color-warning-soft)', fg: 'var(--color-warning-ink)', icon: 'alert' };
				case 'sedang':
					return { label: priorityLabel(p), bg: 'var(--color-info-soft)', fg: 'var(--color-info-ink)', icon: 'clock' };
				default:
					return { label: priorityLabel(p), bg: 'var(--color-surface-elevated)', fg: 'var(--color-text-secondary)', icon: 'clock' };
			}
		}
		if (kind === 'visibility') {
			const v = value as Visibility;
			return v === 'private'
				? { label: 'Private', bg: 'var(--color-surface-elevated)', fg: 'var(--color-text-primary)', icon: 'lock' }
				: { label: 'Publik', bg: 'var(--color-surface-elevated)', fg: 'var(--color-text-secondary)', icon: 'globe' };
		}
		if (kind === 'sla' && sla) {
			if (sla.state === 'overdue' || sla.state === 'breached') {
				return { label: formatSlaLabel(sla), bg: 'var(--color-danger-soft)', fg: 'var(--color-danger-ink)', icon: 'alert' };
			}
			if (sla.state === 'near_due') {
				return { label: formatSlaLabel(sla), bg: 'var(--color-warning-soft)', fg: 'var(--color-warning-ink)', icon: 'clock' };
			}
			if (sla.state === 'met') {
				return { label: formatSlaLabel(sla), bg: 'var(--color-success-soft)', fg: 'var(--color-success-ink)', icon: 'check' };
			}
			return { label: formatSlaLabel(sla), bg: 'var(--color-surface-elevated)', fg: 'var(--color-text-secondary)', icon: 'clock' };
		}
		if (kind === 'duplicate') {
			return { label: 'Duplikat', bg: 'var(--color-surface-elevated)', fg: 'var(--color-text-primary)', icon: 'copy' };
		}
		if (kind === 'sensitive') {
			return { label: 'Sensitif', bg: 'var(--color-danger-soft)', fg: 'var(--color-danger-ink)', icon: 'shield' };
		}
		return { label: value ?? '', bg: 'var(--color-surface-elevated)', fg: 'var(--color-text-primary)', icon: 'check' };
	});
</script>

<span
	class="inline-flex items-center gap-1.5 whitespace-nowrap px-2 py-1 text-xs font-medium tabular-nums"
	style="border-radius: var(--radius-badge); background-color: {meta.bg}; color: {meta.fg};"
>
	<Icon name={meta.icon} size={13} />
	<span>{meta.label}</span>
</span>
