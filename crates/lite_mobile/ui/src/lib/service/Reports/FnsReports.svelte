<script lang='ts'>
	import {invoke} from '@tauri-apps/api/core';
	import {onMount} from 'svelte';
	import type {FnsReportType} from '$lib/models/rustModels/FnsReportType';
	import { dialogBackdrop } from '$lib/rules/dialogBorders';
	import type { ReportStep } from '$lib/models/rustModels/ReportStep';
	import { reportManager } from '$lib/models/Reports/ReportsManager.svelte';
	import { FieldValidator } from '$lib/models/Auth/FieldValidator.svelte';
	import {t} from "$lib/models/Lang";

	let allTypes = $state<FnsReportType[]>([]);
	let curType = $state<FnsReportType | null>(null);

	function selectType(repType: FnsReportType) {
		curType = repType;
		(document.getElementById('reportsFnsAllTypes') as HTMLDialogElement)?.close()
	}

	let selectedYear = $state<number | null>(null);
	let curYear = 2026;
	let minYear = 2000;

	let isYearValid = $derived(
        selectedYear !== null && selectedYear >= minYear && selectedYear <= curYear
    );

	let selectedQuat = $state<number | null>(null);


	let quats = $derived.by<number[]>(() => {
		if (!curType) return [];
		switch (curType) {
			case "Декларация УСН (Доходы 6%)":
			case "Декларация УСН (Доходы - Расходы 15%)":
				return [4];
			default:
				return [1,2,3];
		}
	});

	function selectQuat(numb: number) {
		selectedQuat = numb;
		(document.getElementById('reportsFnsQuates') as HTMLDialogElement)?.close()
	}

	
	let isCmdMakeFnsReportFilesPushed = $state(false);

	let fnsCode = new FieldValidator("Digits4_4", "");

	let isValid = $derived(
		isYearValid && curType != null && selectedQuat != null && fnsCode.isValid
	);

	async function cmdMakeFnsReportFiles() {
		if (isCmdMakeFnsReportFilesPushed || !isValid) {return;}
		try {
			isCmdMakeFnsReportFilesPushed = true;
			let data = {
				reportType: curType,
				year: selectedYear,
				quat: selectedQuat,
				fnsCode: fnsCode.value
			};
			let nextStep: ReportStep = await invoke<ReportStep>(
				'cmd_make_fns_report_files',
				data
			);

			isCmdMakeFnsReportFilesPushed = false;
			reportManager.step = nextStep;
		} catch(err) {
			isCmdMakeFnsReportFilesPushed = false;
			console.error("cmdMakeFnsReportFiles FAILED, err = ", err);
			const nextStep: ReportStep = {TryLater: {text: "ClientServiceError"}};
			reportManager.step = nextStep;
		}
	}


	onMount(async() => {
		allTypes = await invoke<FnsReportType[]>(
			'cmd_get_all_fns_report_types',
			{}
		);
		curYear = await invoke<number>(
			'cmd_get_current_year',
			{}
		);
	});
</script>

<dialog
	class="dial-top-l"
	id="reportsFnsAllTypes"
	onclick={dialogBackdrop}
>	
	<div class="w-100">
		<span class="x-self-c x-cont-c with-info">
			{t("Rep_FnsRep_0")} <!-- Выберите отчет в налоговую | Select tax report -->
		</span>
	</div>
	


	{#each allTypes as repType}
		<div class="w-100">
			<button
				type="button"
				class="but-ye"
				onclick={() => selectType(repType)}
			>
				{repType}
			</button>
		</div>
	{/each}

</dialog>

<dialog
	class="dial-t-l"
	id="reportsFnsQuates"
	onclick={dialogBackdrop}
>
	<div class="w-100">
		<span class="x-self-c x-cont-c with-info">
			{t("Rep_FnsRep_1")} <!-- Выберите квартал | Select quarter -->
		</span>
	</div>

	{#each quats as quat}
		<div>
			<button
				type="button"
				class="but-ye"
				onclick={()=>selectQuat(quat)}
			>	
				{quat}
			</button>
		</div>
	{/each}
</dialog>


<section class="w-100">
	<div class=w-v100>
		<label class="label-close" for="ReportFnsSelectedType">
			{t("Rep_FnsRep_2")} <!-- Выбранный тип отчета | Selected report type -->
		</label>
		<input
			type="text"
			class="input-gr"
			id="ReportFnsSelectedType"
			disabled={true}
			bind:value={curType}
			placeholder={t("Rep_FnsRep_3") /* Тип отчета не выбран | No report type selected */}
		/>
		<button
			type="button"
			class="but-gr"
			disabled={false}
			onclick={()=>(document.getElementById("reportsFnsAllTypes") as HTMLDialogElement)?.showModal()}
		>
			{t("Rep_FnsRep_4")} <!-- Открыть список | Open list -->
		</button>
	</div>
</section>

<section class="w-100">
	<div class="w-v33">
		<label class="label-close" for="taxOrgIdent">
            {t("Rep_FnsRep_8")} <!-- 4-значный номер налоговой | 4-digit tax office code -->
            <span class="input-tool" data-input-tool={t('Rep_FnsRep_12')}>?</span> <!-- если вы уверены что не меняли место регистрации организации и в вашей налоговой не происходило слияний\разделений с момента регистрации вашей организации (ип), то это первые 4 цифры инн. В противном случае посмотрите этот код в сданной отчетности | If you are sure that your organization's registered address has not changed and that your local tax office has not undergone any mergers or divisions since your organization (or individual entrepreneur) was registered, use the first 4 digits of the TIN. Otherwise, find this code in a previously submitted tax report. -->
        </label>
        <input
            id="taxOrgIdent"
            type="text"
            bind:value={fnsCode.value}
            disabled={false}
            placeholder={t("Rep_FnsRep_9") /* Введите 4-значный номер налоговой в которой Вы подаете отчетность | Enter the 4-digit code of the tax office where you submit reports */}
            class="input-gr"
            class:input-error={!fnsCode.isValid}
        />
	</div>
	<div class="w-v33">
		<label class="label-close" for="ReportFnsYear">
			{t("Rep_FnsRep_5")} <!-- Введите год | Enter year -->
		</label>
		<input
			type="number"
			class="input-gr"
			id="ReportFnsYear"
			bind:value={selectedYear}
			placeholder="0000"
			class:input-error={!isYearValid}
		/>
	</div>

	<div class="w-v33">
		<label class="label-close" for="ReportFnsSelectedQuat">
			{t("Rep_FnsRep_6")} <!-- Выберите квартал | Select quarter -->
		</label>
		<select
			id="ReportFnsSelectedQuat"
			class="input-gr"
			bind:value={selectedQuat}
			disabled={false}
			class:input-error={selectedQuat==null}
		>
			<option value={null} disabled selected>{t("Rep_FnsRep_7")}</option> <!-- Выберите период | Select period -->
			{#each quats as quat}
				<option value={quat}>
					{quat}
				</option>
			{/each}
		
		</select>
	</div>
	
</section>

<section class="w-100">
	<div class="w-v100">
		<button
			type="button"
			class="but-gr"
			disabled={!isValid || isCmdMakeFnsReportFilesPushed}
			onclick={cmdMakeFnsReportFiles}
		>	
			{#if isCmdMakeFnsReportFilesPushed}
				<span class="loading-content">
					<span class="loading-spinnet"></span>
					{t("Rep_FnsRep_11")} <!-- формирование отчета | generating report -->
				</span>
			{:else}
				{t("Rep_FnsRep_10")} <!-- Сформировать отчет | Generate report -->
			{/if}
		</button>
	</div>
</section>