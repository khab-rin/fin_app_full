<script lang="ts">
	import '$lib/style/global.css'

	import {pageManager} from '$lib/models/MainManager/MainManager.svelte'
	import { PageType } from "$lib/models/MainManager/PageValues";
	import { operStep } from '$lib/models/Operation/OperationManager.svelte';
	import {currentMchdStep} from '$lib/models/Mchd/mchdManager.svelte';
	import {reportManager} from '$lib/models/Reports/ReportsManager.svelte';
	import { dbStep } from '$lib/models/DataBase/DbManager.svelte';
	import {t} from "$lib/models/Lang";

	function goToOperation() {
		pageManager.Page = PageType.Operation;
		operStep.reload();
	}

	function goToMchd() {
		pageManager.Page = PageType.Mchd;
		currentMchdStep.reload();
	}

	function goToReports() {
		pageManager.Page = PageType.Report;
		reportManager.reload();
	}

	function goToDb() {
		pageManager.Page = PageType.DataBase;
		dbStep.reload();
	}

	async function logOut() {
		await pageManager.logOut();
	}

</script>


{#if !pageManager.totalOff}
	<div class="w-100">
		<div class="w-v100">
			<label
				class="label-close x-self-l"
				for="mainOperationButton"
			>
				{t('LayOut_Page_0')}
			</label>
			<button
				type="button"
				class="but-bl"
				id="mainOperationButton"
				disabled={pageManager.totalOff}
				onclick={goToOperation}
			>
				<span class="t-base x-self-c  t-bold">
					{t('LayOut_Page_1')}
				</span>
			</button>
		</div>
	</div>

	<div class="w-100">

		<div class="w-v100">
			<label
				class="label-close x-self-l"
				for="mainReportsButton"
			>
				{t('LayOut_Page_2')}
			</label>
			<button
				type="button"
				class="but-bl"
				id="mainReportsButton"
				disabled={pageManager.totalOff}
				onclick={goToReports}
			>
				<span class="t-base x-self-c t-bold">
					{t('LayOut_Page_3')}
				</span>
			</button>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<label
				class="label-close x-self-l"
				for="mainMchdButton"
			>
				{t('LayOut_Page_4')}
			</label>
			<button
				type="button"
				class="but-bl"
				id="mainMchdButton"
				disabled={pageManager.totalOff}
				onclick={goToMchd}
			>
				<span class="t-base x-self-c t-bold">
					{t('LayOut_Page_5')}
				</span>
			</button>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<label
				class="label-close x-self-l"
				for="mainDataBase"
			>
				{t('LayOut_Page_6')}
			</label>
			<button
				type="button"
				class="but-bl"
				id="mainMchdButton"
				disabled={pageManager.totalOff}
				onclick={goToDb}
			>
				<span class="t-base x-self-c t-bold">
					{t('LayOut_Page_7')}
				</span>
			</button>
		</div>
	</div>
{/if}