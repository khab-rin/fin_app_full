<script lang='ts'>
	import {reportManager} from '$lib/models/Reports/ReportsManager.svelte';
	import {pageManager} from '$lib/models/MainManager/MainManager.svelte';
	import {t} from "$lib/models/Lang";
	import type {ReportStep} from '$lib/models/rustModels/ReportStep';

	function goToLoading() {
		const nextStep: ReportStep = {Loading: {text: 'Loading'}};
        reportManager.step = nextStep;
	}

	function closeReport() {
		const nextStep: ReportStep = {Loading: {text: 'Loading'}};
        reportManager.step = nextStep;
		pageManager.Page = null;
	}

</script>

{#if reportManager.currentText}
	<div class="w-100">
		<span class="x-self-c x-cont-c with-info">
			{reportManager.currentText}
		</span>
	</div>
{/if}


<svelte:component this={reportManager.getPage}/>


<section class="w-100">
	<div class="w-v50">
		<button
			type="button"
			class="but-pu"
			onclick={goToLoading}
			>
			<span>
				{t('Rep_RepMan_0')} <!-- Меню отчетов | Reports menu -->
			</span>
		</button>
	</div>

	<div class="w-v50">
		<button
			type="button"
			class="but-pu"
			onclick={closeReport}
			>
			<span>
				{t('Rep_RepMan_1')} <!-- Основной экран | Main screen -->
			</span>
		</button>
	</div>
</section>


