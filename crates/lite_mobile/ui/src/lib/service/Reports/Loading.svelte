<script lang='ts'>
	import { reportManager } from '$lib/models/Reports/ReportsManager.svelte';
	import type { ReportStep } from '$lib/models/rustModels/ReportStep';
	import {invoke} from '@tauri-apps/api/core';
	import {t} from "$lib/models/Lang";

	function goToFnsReports() {
		const nextStep: ReportStep = {FnsReports: {text: 'FnsReports'}};
		reportManager.step = nextStep;
	}

	function goToHomeReports() {
		const nextStep: ReportStep = {HomeReports: {text: 'HomeReports'}};
		reportManager.step = nextStep;
	}


</script>

<div class="w-100">
	<div class="w-v100">
		<button
			class="but-bl"
			type="button"
			disabled={false}
			onclick={goToFnsReports}
		>
			{t('Rep_Loa_0')} <!-- Отчеты для налоговой | Tax reports -->
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v100">
		<button
			class="but-bl"
			type="button"
			disabled={false}
			onclick={goToHomeReports}
		>
			{t('Rep_Loa_1')} <!-- Внутренние управленческие отчеты | Internal management reports -->
		</button>
	</div>
</div>