<script lang='ts'>
	import { pageManager } from "$lib/models/MainManager/MainManager.svelte";
	import { PageType } from "$lib/models/MainManager/PageValues";
	import {t} from "$lib/models/Lang";

	import {dbStep} from '$lib/models/DataBase/DbManager.svelte';
	import {operStep} from '$lib/models/Operation/OperationManager.svelte';
	import {reportManager} from '$lib/models/Reports/ReportsManager.svelte'
	import {currentMchdStep} from '$lib/models/Mchd/mchdManager.svelte';



	function goToOper() {
		operStep.reload();
		pageManager.Page = PageType.Operation;
	}

	function goToMchd() {
		currentMchdStep.reload();
		pageManager.Page = PageType.Mchd;
	}

	function goToReport() {
		reportManager.reload();
		pageManager.Page = PageType.Report;
	}

	function goToDb() {
		dbStep.reload();
		pageManager.Page = PageType.DataBase;
	}


</script>

<div class="w-100">
	<div class="w-v100">
		<label class="label-close" for="mainGoToOper">
			{t('LayOut_Page_1')}
		</label>
		<button 
			class="but-bl"
			id="mainGoToOper"
			onclick={goToOper}
		>
			{t('LayOut_Page_2')}
		</button>
	</div>
</div>


<div class="w-100">
	<div class="w-v100">
		<label class="label-close" for="mainGoToReport">
			{t('LayOut_Page_3')}
		</label>
		<button 
			class="but-bl"
			id="mainGoToReport"
			onclick={goToReport}
		
		>
			{t('LayOut_Page_4')}
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v100">
		<label class="label-close" for="maingoToMchd">
			{t('LayOut_Page_5')}
		</label>
		<button 
			class="but-bl"
			id="maingoToMchd"
			onclick={goToMchd}
		>
			{t('LayOut_Page_6')}
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v100">
		<label class="label-close" for="maingoToMchd">
			{t('LayOut_Page_7')}
		</label>
		<button 
			class="but-bl"
			id="maingoToMchd"
			onclick={goToDb}
		>
			{t('LayOut_Page_8')}
		</button>
	</div>
</div>

