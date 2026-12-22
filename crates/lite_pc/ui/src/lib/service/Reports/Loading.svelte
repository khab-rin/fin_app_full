<script lang='ts'>
	import { reportManager } from '$lib/models/Reports/ReportsManager.svelte';
	import type { ReportStep } from '$lib/models/rustModels/ReportStep';
	import {t} from '$lib/models/Lang';

	function goToFnsReports() {
		const nextStep: ReportStep = {FnsReports: {text: 'FnsReports'}};
		reportManager.step = nextStep;
	}

	function goToHomeReports() {
		const nextStep: ReportStep = {HomeReports: {text: 'HomeReports'}};
		reportManager.step = nextStep;
	}


</script>

<section class="w-40">
	<button
		class="but-gr"
		type="button"
		disabled={false}
		onclick={goToFnsReports}
	>
		{t('Rep_Loa_0')} <!-- Отчеты для налоговой | Tax reports -->
	</button>
</section>

<section class="w-40">
	<button
		class="but-gr"
		type="button"
		disabled={false}
		onclick={goToHomeReports}
	>
		{t('Rep_Loa_1')} <!-- Внутренние управленческие отчеты | Internal management reports -->
	</button>
</section>


