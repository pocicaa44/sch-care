<script lang="ts">
	import '@fontsource/inter/400.css';
	import '@fontsource/inter/500.css';
	import '@fontsource/inter/600.css';
	import '@fontsource/inter/700.css';
	import '../app.css';
	import type { Snippet } from 'svelte';
	import { onMount } from 'svelte';
	import { appState } from '$lib/auth.svelte';
	import Toast from '$lib/components/Toast.svelte';

	let { children }: { children: Snippet } = $props();

	onMount(() => {
		appState.initAppearance();
		void appState.loadBranding();
		void appState.checkSession();
	});
</script>

{@render children()}
<Toast />
