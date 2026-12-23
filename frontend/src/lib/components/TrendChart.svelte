<script lang="ts">
	import { onDestroy } from 'svelte';
	import type { Chart as ChartType } from 'chart.js';
	import { appState } from '$lib/auth.svelte';
	import type { BucketCount } from '$lib/types';

	let {
		kind,
		data,
		label,
		ariaLabel
	}: {
		kind: 'line' | 'bar';
		data: BucketCount[];
		label: string;
		ariaLabel: string;
	} = $props();

	let canvas = $state<HTMLCanvasElement | null>(null);
	let chart: ChartType | null = null;

	$effect(() => {
		const el = canvas;
		const rows = data;
		const chartKind = kind;
		const seriesLabel = label;
		const _themeTick = appState.appearance;
		if (!el) return;

		let cancelled = false;
		(async () => {
			const {
				Chart,
				CategoryScale,
				LinearScale,
				PointElement,
				LineElement,
				LineController,
				BarElement,
				BarController,
				Tooltip
			} = await import('chart.js');
			if (cancelled) return;

			Chart.register(
				CategoryScale,
				LinearScale,
				PointElement,
				LineElement,
				LineController,
				BarElement,
				BarController,
				Tooltip
			);

			const css = getComputedStyle(document.documentElement);
			const primary = css.getPropertyValue('--color-primary').trim() || '#0F766E';
			const textSec = css.getPropertyValue('--color-text-secondary').trim() || '#64748B';
			const grid = css.getPropertyValue('--color-border').trim() || '#E2E8F0';

			if (chart) chart.destroy();
			chart = new Chart(el, {
				type: chartKind,
				data: {
					labels: rows.map((r) => r.label),
					datasets: [
						{
							label: seriesLabel,
							data: rows.map((r) => r.count),
							borderColor: primary,
							backgroundColor: primary,
							borderWidth: 2,
							pointRadius: chartKind === 'line' ? 3 : 0,
							tension: 0.2,
							borderRadius: chartKind === 'bar' ? 4 : 0
						}
					]
				},
				options: {
					responsive: true,
					maintainAspectRatio: false,
					animation: false,
					plugins: {
						legend: { display: false },
						tooltip: { intersect: false, mode: 'index' }
					},
					scales: {
						x: {
							grid: { display: false },
							ticks: { color: textSec, font: { size: 11 } }
						},
						y: {
							beginAtZero: true,
							grid: { color: grid },
							ticks: { color: textSec, precision: 0, font: { size: 11 } }
						}
					}
				}
			});
		})();

		return () => {
			cancelled = true;
		};
	});

	onDestroy(() => {
		chart?.destroy();
	});
</script>

<div class="relative h-56 w-full" role="img" aria-label={ariaLabel}>
	<canvas bind:this={canvas}></canvas>
</div>
