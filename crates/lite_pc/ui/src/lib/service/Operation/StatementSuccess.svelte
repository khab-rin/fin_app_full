

<script lang='ts'>
	import {onMount} from 'svelte';
	import {invoke} from '@tauri-apps/api/core';
	import {dialogBackdrop} from '$lib/rules/dialogBorders'
	import {openDialogRight} from '$lib/rules/dialogBorders';
	import {fitText} from '$lib/rules/text';
	import { FieldValidator } from '$lib/models/Auth/FieldValidator.svelte';
	import {operStep} from '$lib/models/Operation/OperationManager.svelte';
	import { OperationType } from '$lib/models/Operation/OperationValues';
	import { StateProcessor } from '$lib/models/Operation/StatementProcessor.svelte';
	import { nulls } from '$lib/rules/nulls.svelte';
	import type { Company } from '$lib/models/rustModels/Company';
	import type { Contract } from '$lib/models/rustModels/Contract';
	import type { OperationStep } from '$lib/models/rustModels/OperationStep';
	import {t} from '$lib/models/Lang';

	let processor = new StateProcessor;

	let compInn = new FieldValidator('CompInn', '');
	let kpp = new FieldValidator('Kpp', '');
	let changeCtrptyPushed = $state(false);

	let isNewContractPushed = $state(false);

	function changeContract(contract: Contract) {
		processor.curOper?.changeContract(contract);
		(document.getElementById('operStatSuccContrDial') as HTMLDialogElement)?.close();
	}

	async function selectCtrPty(ctrPty: Company) {
		if (processor == null || processor.curOper == null) {return;}
		await processor.curOper.selectCtrPty(ctrPty);
		(document.getElementById('operStateSuccAllCompanys') as HTMLDialogElement)?.close();
	}

	let isProcessOperationsPushed = $state(false);

	async function cmdAddNewContract() {
		if (isNewContractPushed) return;
		try {
			isNewContractPushed = true;
			await processor.curOper?.cmdAddNewContract();
			isNewContractPushed = false;
			(document.getElementById('OperStatSeccNewContractDialog') as HTMLDialogElement)?.close()
		} catch(err) {
			const next_step: OperationStep = {
				TryLater:{text:"LoadingInfo"}
			}
			console.error("cmdAddNewContract FAILED, err = ", err);
			isNewContractPushed = false;
			operStep.step = next_step;
		}
	}

	async function changeCtrpty() {
		if (processor == null || processor.curOper == null) {return}
		if (changeCtrptyPushed || !kpp.isValid || !compInn.isValid) {return;}
		changeCtrptyPushed = true;
		try {
			await processor.curOper.cmdChangeCtrPty(compInn.value, kpp.value);
			(document.getElementById('OperStatSuccNewCtrptyDialog') as HTMLDialogElement)?.close();
			changeCtrptyPushed = false;

		} catch(err) {
			const next_step: OperationStep = {
				TryLater:{text:"LoadingInfo"}
			}
			console.error("cmdChangeCtrPty FAILED, err = ", err);
			changeCtrptyPushed = false;
			operStep.step = next_step;
		}
	}

	async function cmdProcessOperations() {
		if (isProcessOperationsPushed) {return;}
		try {
			const next_step = await invoke<OperationStep>(
				"cmd_process_operations",
				{optionOperations: processor.rustOperations}
			);
			isProcessOperationsPushed = false;
			operStep.step = next_step;
		} catch(err) {
			const next_step: OperationStep = {TryLater: {text: "LoadingInfo"}};
			console.error("cmdProcessOperations FAILED, err = ", err);
			isProcessOperationsPushed = false;
			operStep.step = next_step;
		}
	}


	onMount(async() => {
		if (OperationType.StatementSuccess in operStep.step) {
			await processor.init(operStep.step.StatementSuccess.operations)
			if (processor.curOper == null) {return;}
			await processor.curOper.cmdGetAllCompanys();
		} else {
			const next_step: OperationStep = {
				TryLater: {
					text: "LoadingInfo"
				}
			};
			console.error('System Logic Error, wrong current step');
			operStep.step = next_step;
		}
	})
</script>

{#if processor}
	<section class="w-40">
		<h4 class="t-fill w-g100 x-ce">
			{t('Ope_StaSuc_0')} {processor.unProcceed} <!-- Необработанных операций - | Unprocessed transactions - -->
		</h4>
	</section>
{/if}

{#if processor && processor.curOper}
	<section class="w-40">
		<div class="w-v70">
			<label class="label-close" for="operStatSuccCtrPtyName">
				{t('Ope_StaSuc_1')} <!-- Выбранный контрагент | Selected counterparty -->
			</label>
			<input
				class="input-gr"
				type="text"
				id="operStatSuccCtrPtyName"
				disabled={true}
				placeholder={t('Ope_StaSuc_2') /* Контрагент не выбран | No counterparty selected */}
				value={processor.curOper.ctrPty?.metadata.comp_name?.short_egrul_name ?? ""}
				class:input-error={processor.curOper.ctrPty?.comp_id == nulls.value?.id.comp_id}
			/>
		</div>

		<div class="w-v30">
			<label class="label-close" for="OperStatSuccChangCtrty">&nbsp;</label>
			<button 
				type="button"
				class="but-gr x-self-c"
				disabled={false}
				onclick={(e)=>openDialogRight(e, "OperStatSuccNewCtrptyDialog")}
				id="OperStatSuccChangCtrty"
			>	
				<span class="t-but">
					{t('Ope_StaSuc_3')} <!-- Новый контрагент | New counterparty -->
				</span>
				
			</button>
		</div>

		<div class="w-v30">
			<label class="label-close" for="OperStatSuccSelectCtrPty">&nbsp;</label>
			<button 
				type="button"
				class="but-gr x-self-c"
				disabled={false}
				onclick={(e)=>openDialogRight(e, "operStateSuccAllCompanys")}
				id="OperStatSuccChangCtrty"
			>	
				<span class="t-but">
					{t('Ope_StaSuc_4')} <!-- Сменить контрагента | Change counterparty -->
				</span>
				
			</button>
		</div>	
	</section>

	<section class=w-60>
		<div class="w-v33">
			<label class="label-close" for="operStatSuccDebet">
				{t('Ope_StaSuc_5')} {processor.curOper.debetStr} <!-- Дебет | Debit -->
			</label>
			<input
				class = "input-gr"
				type="text"
				id="operStatSuccDebet"
				bind:value={processor.curOper.data.debet.value}
				disabled={false}
				placeholder={t('Ope_StaSuc_6') /* Номер счета | Account number */}
				class:input-error={!processor.curOper.data.debet.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="operStatSuccCredit">
				{t('Ope_StaSuc_7')} {processor.curOper.creditStr} <!-- Кредит | Credit -->
			</label>
			<input
				class = "input-gr"
				type="text"
				id="operStatSuccCredit"
				bind:value={processor.curOper.data.credit.value}
				disabled={false}
				placeholder={t('Ope_StaSuc_8') /* Номер счета | Account number */}
				class:input-error={!processor.curOper.data.credit.isValid ||
					!processor.curOper.isCompare
				}
			/>
		</div>

		<div class="w-v20">
			<label class="label-close" for="operStatSuccAmnt">
				{t('Ope_StaSuc_9')} <!-- Сумма операции | Transaction amount -->
			</label>
			<input
				class = "input-gr"
				type="text"
				id="operStatSuccAmnt"
				bind:value={processor.curOper.data.amount.value}
				disabled={false}
				placeholder={t('Ope_StaSuc_10') /* xxx.xx | xxx.xx */}
				class:input-error={!processor.curOper.data.amount.isValid}
			/>
		</div>

		<div class="w-v15">
			<label class="label-close" for="operStatSuccOperDate">
				{t('Ope_StaSuc_11')} <!-- Дата операции | Transaction date -->
			</label>
			<input
				class="input-gr"
				type="text"
				id="operStatSuccOperDate"
				bind:value={processor.curOper.data.operDate.value}
				disabled={false}
				placeholder={t('Ope_StaSuc_12') /* xx.xx.xxxx | xx.xx.xxxx */}
				class:input-error={!processor.curOper.data.operDate.isValid}
			/>
		</div>
	</section>

	<section class="w-40">
		<div class="w-v60">
			<label class="label-close" for="operStatSuccContrInfo">
				{t('Ope_StaSuc_13')} <!-- Информация о договоре | Contract information -->
			</label>
			<input
				class="input-gr"
				type="text"
				id="operStatSuccContrInfo"
				disabled={true}
				placeholder={t('Ope_StaSuc_14') /* без договора | no contract */}
				bind:value={processor.curOper.contrStr}
			/>
		</div>

		<div class="w-v20">
			<button 
				type="button"
				class="but-ye"
				disabled={false}
				onclick={(e)=>openDialogRight(e, "OperStatSeccNewContractDialog")}
			>
				<span class="t-fill" use:fitText>
					{t('Ope_StaSuc_15')} <!-- Новый договор | New contract -->
				</span>
				
			</button>
		</div>

		<div class="w-v20">
			<button 
				type="button"
				class="but-ye"
				disabled={false}
				onclick={(e)=>openDialogRight(e,"operStatSuccContrDial")}
			>
				<span class="t-fill" use:fitText>
					{t('Ope_StaSuc_16')} <!-- Список договоров | Contract list -->
				</span>
			</button>
		</div>
	</section>

	<section class="w-20">
		<div class="w-v100">
			<label class="label-close" for="StateSuccIsDupl">
				{t('Ope_StaSuc_17')} <!-- Признак дубликата | Duplicate flag -->
			</label>
			<input
				class = "input-gr"
				type="text"
				id="StateSuccIsDupl"
				bind:value={processor.curOper.isDuplicateStr}
				disabled={true}
			/>
		</div>
	</section>

	<section class="w-60">
		<div class="w-v100">
			<label class="t-bl label-close" for="operStatSuccComment">
				{t('Ope_StaSuc_18')} <!-- Комментарий операции | Transaction comment -->
			</label>
			<p class="t-fill w-g100" id="operStatSuccComment">
				{processor.curOper.comment}
			</p>
		</div>
	</section>

	<section class="w-40">
		<div class="w-v100">
			<button
				type="button"
				class="but-bl"
				id="StateSuccProcessBut"
				onclick={() => processor.makeRust()}
				disabled={!processor.curOper.isValid}
			>
				{t('Ope_StaSuc_19')} <!-- Обработать | Process -->
			</button>
		</div>
	</section>
		
	<section class="w-40">
		<div class="w-v50">
			<button
				type="button"
				class="but-pu"
				onclick={() => processor.prev()}
			>
				{t('Ope_StaSuc_20')} <!-- Пред. операция | Prev. transaction -->
			</button>
		</div>

		<div class="w-v50">
			<button
				type="button"
				class="but-pu"
				onclick={() => processor.next()}
			>
				{t('Ope_StaSuc_21')} <!-- След. операция | Next transaction -->
			</button>
		</div>
	</section>
{/if}


{#if (processor && processor.unProcceed == 0)}
	<section class="w-40">
		<div class="w-v100">
			<button
				type="button"
				class="but-bl"
				disabled={isProcessOperationsPushed || processor.unProcceed > 0}
				onclick={cmdProcessOperations}
			>	
				{#if isProcessOperationsPushed}
					<span class="loading-content">
						<span class="loading-spinner"></span>
						{t('Ope_StaSuc_23')} <!-- Сохранение | Saving -->
					</span>
				{:else}
					{t('Ope_StaSuc_22')} <!-- Сохранить операции | Save transactions -->
				{/if}
				
			</button>
		</div>
	</section>
{/if}

<dialog 
	class="dial-ver" 
	id="operStatSuccContrDial"
	onclick={dialogBackdrop}
	
>
	<section class="w-100">
		<span class="w-g100 t-fill x-ce">
			{t('Ope_StaSuc_24')} <!-- Выберите договор | Select contract -->
		</span>
	</section>
	{#if processor && processor.curOper}
		{#each processor.curOper?.allPossContracts as contract}
			<section class="w-100">
				<div class="w-g100 t-fill">
					<button
						class="but-ye"
						type="button"
						onclick={() => changeContract(contract)}
					>
						<span class="w-g100 x-ce t-fill">
							{processor.curOper.anyContractStr(contract)}
						</span>
					</button>
				</div>
			</section>
		{/each}
	{/if}
</dialog>

<dialog
	class="dial-ver"
	id="OperStatSeccNewContractDialog"
	onclick={dialogBackdrop}
>
	
	<div class="w-100">
		<g4 class="w-g100 t-fill x-ce">Введите данные нового договора</g4>
	</div>
	
	{#if processor && processor.curOper} 
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrNum">
					{t('Ope_StaSuc_25')} <!-- Номер договора | Contract number -->
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrNum"
					bind:value={processor.curOper.newContrData.contractNum.value}
					placeholder={t('Ope_StaSuc_26') /* Строка до 50 знаков | String up to 50 characters */}
					class:input-error={!processor.curOper.newContrData.contractNum.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrDate">
					{t('Ope_StaSuc_27')} <!-- Дата договора | Contract date -->
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrDate"
					bind:value={processor.curOper.newContrData.contractDate.value}
					placeholder="00.00.0000"
					class:input-error={!processor.curOper.newContrData.contractDate.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrTittle">
					{t('Ope_StaSuc_28')} <!-- Название договора | Contract name -->
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrTittle"
					bind:value={processor.curOper.newContrData.contractTitle.value}
					placeholder={t('Ope_StaSuc_29') /* Строка до 50 знаков | String up to 50 characters */}
					class:input-error={!processor.curOper.newContrData.contractTitle.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrStFDate">
					{t('Ope_StaSuc_30')} <!-- Дата начала | Start date -->
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrStFDate"
					bind:value={processor.curOper.newContrData.contractStDate.value}
					placeholder="00.00.0000"
					class:input-error={!processor.curOper.newContrData.contractStDate.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrEndFDate">
					{t('Ope_StaSuc_31')} <!-- Дата окончания | End date -->
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrEndFDate"
					bind:value={processor.curOper.newContrData.contractEndDate.value}
					placeholder="00.00.0000"
					class:input-error={!processor.curOper.newContrData.contractEndDate.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrCurrency">
					{t('Ope_StaSuc_32')} <!-- Валюта договора | Contract currency -->
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrCurrency"
					bind:value={processor.curOper.newContrData.contractCurrency.value}
					placeholder={t('Ope_StaSuc_33') /* РУБ | RUB */}
					class:input-error={!processor.curOper.newContrData.contractCurrency.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContramnt">
					{t('Ope_StaSuc_34')} <!-- Сумма договора | Contract amount -->
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContramnt"
					bind:value={processor.curOper.newContrData.contractTotAmnt.value}
					placeholder={t('Ope_StaSuc_35') /* Сумма в валюте договора | Amount in contract currency */}
					class:input-error={!processor.curOper.newContrData.contractTotAmnt.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrDeffDays">
					{t('Ope_StaSuc_36')} <!-- Рассрочка в днях | Installment period in days -->
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrDeffDays"
					bind:value={processor.curOper.newContrData.contractDefDays.value}
					placeholder={t('Ope_StaSuc_37') /* Количество дней | Number of days */}
					class:input-error={!processor.curOper.newContrData.contractDefDays.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrDescr">
					{t('Ope_StaSuc_38')} <!-- Описание договора | Contract description -->
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrDescr"
					bind:value={processor.curOper.newContrData.contractDescr.value}
					placeholder={t('Ope_StaSuc_39') /* Краткое описание | Brief description */}
					class:input-error={!processor.curOper.newContrData.contractDescr.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<button 
					class="but-ye"
					type="button"
					onclick={cmdAddNewContract}
					disabled={!processor.curOper.isNewContractValid || isNewContractPushed}
				>
					{t('Ope_StaSuc_40')} <!-- Добавить договор | Add contract -->
				</button>
			</div>
		</div>
	{/if}
</dialog>

<dialog 
	class="dial-ver"
	id="operStateSuccAllCompanys"
>
	<section class="w-100">
		<div class="w-v100">
			<h4 class="t-fill w-g100 x-ce">
				{t('Ope_StaSuc_41')} <!-- Выберите контрагента | Select counterparty -->
			</h4>
		</div>
	</section>
	{#if processor && processor.curOper}
		{#each processor.curOper.allCtrPtys as ctrPty}
			<section class="w-100">
				<div class="w-v100">
					<button
						type="button"
						class="but-ye"
						disabled={false}
						onclick={()=> selectCtrPty(ctrPty)}

					>
						<span class="t-fill" use:fitText>
							{ctrPty.metadata.comp_name?.short_egrul_name ?? ""}
						</span>
						
					</button>
				</div>
			</section>	
		{/each}
	{/if}
	<section class="w-100">
		<div class="w-v100">
			<button
				type="button"
				class="but-bl"
				disabled={false}
				onclick={()=>(document.getElementById("operStateSuccAllCompanys") as HTMLDialogElement)?.close()}
			>
				{t('Ope_StaSuc_42')} <!-- Закрыть окно | Close window -->
			</button>
		</div>
	</section>
</dialog>


<dialog
	class="dial-gor"
	id="OperStatSuccNewCtrptyDialog"
>
	<div class="w-v40">
		<label class="label-close" for="operManualNewCtrPryInn">
			{t('Ope_StaSuc_43')} <!-- Инн организации | Organization TIN -->
		</label>
		<input
			class="input-ye"
			id="operManualNewCtrPryInn"
			type="text"
			placeholder={t('Ope_StaSuc_44') /* 10 | 12 цифр | 10 | 12 digits */}
			bind:value={compInn.value}
			class:input-error={!compInn.isValid}
		/>
	</div>
	<div class="w-v40">
		<label class="label-close" for="operManualNewCtrPryKpp">
			{t('Ope_StaSuc_45')} <!-- Кпп орназизации | Organization KPP -->
		</label>
		<input
			class="input-ye"
			id="operManualNewCtrPryKpp"
			type="text"
			placeholder={t('Ope_StaSuc_46') /* 10 | 12 цифр | 10 | 12 digits */}
			bind:value={kpp.value}
			class:input-error={!kpp.isValid}
		/>
	</div>

	<div class="w-v20">
		<button
			type="button"
			class="but-ye"
			disabled={!compInn.isValid || !kpp.isValid}
			onclick={changeCtrpty}
		>
			{t('Ope_StaSuc_47')} <!-- Добавить нового контрагента | Add new counterparty -->
		</button>
	</div>
</dialog>