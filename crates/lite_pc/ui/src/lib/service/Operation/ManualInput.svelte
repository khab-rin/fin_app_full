<script lang='ts'>
	import {invoke} from '@tauri-apps/api/core';
	import {openDialogRight} from '$lib/rules/dialogBorders';
	import {fitText} from '$lib/rules/text';
	import { FieldValidator } from '$lib/models/Auth/FieldValidator.svelte';
	import { OperationSvelte } from '$lib/models/Operation/OperationSvelte.svelte';
	import {operStep} from '$lib/models/Operation/OperationManager.svelte';
	import type { OperationStep } from '$lib/models/rustModels/OperationStep';
	import type { Company } from '$lib/models/rustModels/Company';
	import type {Contract} from '$lib/models/rustModels/Contract';
	import { onMount } from 'svelte';
	import type { OperationDto } from '$lib/models/rustModels/OperationDto';
	import {t} from '$lib/models/Lang';


	let curOper = $state<OperationSvelte>(new OperationSvelte());
	let rustOperations: OperationDto[] = $state<OperationDto[]>([]);


	let isChangeCtrPtyPushed = $state(false);
	let kpp = new FieldValidator('Kpp', '');
	let compInn = new FieldValidator('CompInn', '');

	async function changeCtrpty() {
		if (isChangeCtrPtyPushed || !kpp.isValid || !compInn.isValid) {return;}
		isChangeCtrPtyPushed = true;
		try {
			await curOper.cmdChangeCtrPty(compInn.value, kpp.value);
			(document.getElementById('OperManualNewCtrptyDialog') as HTMLDialogElement)?.close();
			isChangeCtrPtyPushed = false;

		} catch(err) {
			const next_step: OperationStep = {
				TryLater:{text:"ClientApiSystemError"}
			}
			console.error("cmdChangeCtrPty FAILED, err = ", err);
			isChangeCtrPtyPushed = false;
			operStep.step = next_step;
		}
	}

	async function selectCtrPty(ctrPty: Company) {
		await curOper.selectCtrPty(ctrPty);
		(document.getElementById('operManualAllCompanys') as HTMLDialogElement)?.close();
	}

	let isNewContractPushed = $state(false);

	async function changeContract(contract: Contract) {
		await curOper.changeContract(contract);
		(document.getElementById('OperManualAllContracts') as HTMLDialogElement)?.close();
	}

	async function cmdAddNewContract() {
		if (isNewContractPushed) {return;}
		if (!curOper.ctrPty) {
			operStep.currentText = "MissCtrptyForContract";
			return;
		}
		isNewContractPushed = true;
		try {
			await curOper.cmdAddNewContract();
			isNewContractPushed = false;
			(document.getElementById('OperManualNewContractDialgo') as HTMLDialogElement)?.close();
			isNewContractPushed = false;
		} catch(err) {

			console.error("cmdAddNewContract FAILED, err = ", err);
			const nextStep: OperationStep = {
				TryLater: {text:"ClientApiSystemError"}
			};
			isNewContractPushed = false;
			operStep.step = nextStep;
		}	
	}


	let isAddOperationPushed = $state(false);
	async function addOperation() {
		if (isAddOperationPushed) {return;}
		isAddOperationPushed = true;

		try {
			let operation = curOper.makeRust();
			if (operation != null) {
				rustOperations.push(operation);
				await curOper.reset();
				compInn.asyncSet('');
				kpp.asyncSet('');
				isAddOperationPushed = false;
			}
		} catch(err) {
			console.error("addOperation FAILED, err = ", err);
			let nextStep: OperationStep = {TryLater :{text: "ClientApiSystemError"}}
			isAddOperationPushed = false;
			operStep.step = nextStep;
		}
		
	}

	let isProcessOperationsPushed = $state(false);
	async function cmdProcessOperations() {
		if (isProcessOperationsPushed) {return;}
		isProcessOperationsPushed = true;
		try {
			const nextStep = await invoke<OperationStep>(
				'cmd_process_operations', 
				{optionOperations: rustOperations}
			);
			isProcessOperationsPushed = false;
			operStep.step = nextStep;
		} catch(err) {
			console.error('cmdProcessOperations FAILED, err = ', err);
			const next_step: OperationStep = {TryLater: {text: "ClientApiSystemError"}};
			isProcessOperationsPushed = false;
			operStep.step = next_step;

		}
	}

	onMount(async() => {
		try {
			await Promise.all([
				curOper.cmdGetUserCompId(),
				curOper.cmdGetToday(),
				curOper.cmdGetAllCompanys(),
			]);

		} catch(err) {
			let nextStep:OperationStep = {
				TryLater: {text: "ClientApiSystemError"}
				
			}
			console.error("cmdGetUserCompId FAILED, err = ", err);
			operStep.step = nextStep;
		}
	});
</script>


<section class="w-50">
	<div class="w-v40">
		<div>
			<label class="label-close" for="operManualCtrPtyName">
				{t('Ope_ManInp_0')} <!-- Выбранный контрагент | Selected counterparty -->
			</label>
			<input
				id="operManualCtrPtyName"
				class="input-gr"
				type="text"
				disabled={true}
				placeholder={t('Ope_ManInp_1') /* Контрагент не выбран | No counterparty selected */}
				value={curOper.ctrPty?.metadata.comp_name?.short_egrul_name ?? ""}
			/>
		</div>
	</div>
	<div class="w-v30">
		<button
			type="button"
			class="but-ye"
			disabled={false}
			onclick={(e)=>openDialogRight(e, "OperManualNewCtrptyDialog")}
		>
			<span class="t-fill" use:fitText>
				{t('Ope_ManInp_2')} <!-- Добавить нового контрагента | Add new counterparty -->
			</span>
			
		</button>
	</div>
	<div class="w-v30">
		<button
			type="button"
			class="but-ye"
			disabled={false}
			onclick={(e) => openDialogRight(e, "operManualAllCompanys")}
		>	
			<span class="t-fill" use:fitText>
				{t('Ope_ManInp_3')} <!-- Выбрать контрагента | Select counterparty -->
			</span>
		</button>
	</div>
</section>

<section class="w-50">
	<div class="w-v30">
		<label class="label-close" for="operManualDebet">
			{t('Ope_ManInp_4')} {curOper.debetStr} <!-- Дебет | Debit -->
		</label>
		<input
			class ="input-gr"
			type="text"
			id="operManualDebet"
			bind:value={curOper.data.debet.value}
			disabled={false}
			placeholder={t('Ope_ManInp_5') /* Номер счета | Account number */}
			class:input-error={!curOper.data.debet.isValid}
		/>
	</div>

	<div class="w-v30">
		<label class="label-close" for="operManualCred">
			{t('Ope_ManInp_6')} {curOper.creditStr} <!-- Кредит | Credit -->
		</label>
		<input
			class ="input-gr"
			type="text"
			id="operManualCred"
			bind:value={curOper.data.credit.value}
			disabled={false}
			placeholder={t('Ope_ManInp_7') /* Номер счета | Account number */}
			class:input-error={!curOper.data.credit.isValid}
		/>
	</div>

	<div class="w-v20">
		<label class="label-close" for="operManualAmnt">
			{t('Ope_ManInp_8')} <!-- Сумма операции | Transaction amount -->
		</label>
		<input
			class ="input-gr"
			type="text"
			id="operManualAmnt"
			bind:value={curOper.data.amount.value}
			disabled={false}
			placeholder={t('Ope_ManInp_9') /* Сумма операции | Transaction amount */}
			class:input-error={!curOper.data.amount.isValid}
		/>
	</div>
	<div class="w-v20">
		<label
			class="label-close" 
			for="OperManualOperDate"
		>
			{t('Ope_ManInp_10')} <!-- Дата операции | Transaction date -->
		</label>
		<input
			type="text"
			class="input-gr"
			id="OperManualOperDate"
			placeholder="00.00.0000"
			bind:value={curOper.data.operDate.value}
			class:input-error={!curOper.data.operDate.isValid}
		/>
	</div>
</section>


<div class="w-50">
	<div class="w-v50">
		<label class="label-close" for="operManualContrInfo">{t('Ope_ManInp_11')}</label> <!-- Информация о договоре | Contract information -->
		<input
			class="input-gr"
			type="text"
			id="operManualContrInfo"
			disabled={true}
			placeholder={t('Ope_ManInp_12') /* без договора | no contract */}
			bind:value={curOper.contrStr}
		/>
	</div>

	<div class="w-v25">
		<button
			type="button"
			class="but-ye"
			disabled={false}
			onclick={(e)=>openDialogRight(e, "OperManualAllContracts")}
		>
			{t('Ope_ManInp_13')} <!-- Список договоров | Contract list -->
		</button>
	</div>

	<div class="w-v25">
		<button
			type="button"
			class="but-ye"
			disabled={false}
			onclick={(e)=> openDialogRight(e, "OperManualNewContractDialgo")}
		>
			{t('Ope_ManInp_14')} <!-- Создать договор | Create contract -->
		</button>
	</div>
</div>

<div class="w-50">
	<div class="w-v50">
		<label
			class="label-close" 
			for="OperManuelDocType"
		>
			{t('Ope_ManInp_15')} <!-- Тип первичного документа | Primary document type -->
			<span class="input-tool" style="text-transform: none;" data-input-tool={t('Ope_ManInp_47')}>?</span> <!-- Введите название документа полностью, либо первые буквы - например пп - платежное поручение, бо - банковский ордер | Enter the full document name or its first letters — e.g., po for payment order, bo for bank order -->
		</label>
		<input
			type="text"
			class="input-gr"
			id="OperManuelDocType"
			placeholder={t('Ope_ManInp_16') /* строка до 50 знаков | string up to 50 characters */}
			bind:value={curOper.data.docType.value}
			class:input-error={!curOper.data.docType.isValid}
		/>
	</div>

	<div class="w-v25">
		<label
			class="label-close" 
			for="OperManuelDocNum"
		>
			{t('Ope_ManInp_17')} <!-- Номер первичного документа | Primary document number -->
		</label>
		<input
			type="text"
			class="input-gr"
			id="OperManuelDocNum"
			placeholder={t('Ope_ManInp_18') /* строка до 50 знаков | string up to 50 characters */}
			bind:value={curOper.data.docNum.value}
			class:input-error={!curOper.data.docNum.isValid}
		/>
	</div>

	<div class="w-v25">
		<label
			class="label-close" 
			for="OperManuelDocDate"
		>
			{t('Ope_ManInp_19')} <!-- Дата первичного документа | Primary document date -->
		</label>
		<input
			type="text"
			class="input-gr"
			id="OperManuelDocDate"
			placeholder="00.00.0000"
			bind:value={curOper.data.docDate.value}
			class:input-error={!curOper.data.docDate.isValid}
		/>
	</div>

</div>

<div class="w-25">
	<div class="w-v100">
		<label for="OperManualIsDupl">
			{t('Ope_ManInp_20')} <!-- Признак дупликата | Duplicate flag -->
		</label>
		<input
			class="input-gr"
			type="text"
			id="OperManualIsDupl"
			bind:value={curOper.isDuplicateStr}
			disabled={true}
		/>

	</div>
</div>

<section class="w-50">
	<div class="w-v50">
		<button
			type="button"
			class="but-bl"
			disabled={!curOper.isValid || isAddOperationPushed}	
			onclick={addOperation}
		>
			{t('Ope_ManInp_21')} <!-- сформировать операцию | generate transaction -->
		</button>
	</div>

	<div class="w-v50">
		<button
			type="button"
			class="but-bl"
			disabled={false}	
			onclick={cmdProcessOperations}
		>
			{t('Ope_ManInp_22')} <!-- Загрузить операции | Upload transactions -->
		</button>
	</div>
</section>


<dialog 
	class="dial-ver"
	id="operManualAllCompanys"
>
	<section class="w-100">
		<div class="w-v100">
			<h4 class="t-fill w-g100 x-ce">
				{t('Ope_ManInp_23')} <!-- Выберите контрагента | Select counterparty -->
			</h4>
		</div>
	</section>

	{#each curOper.allCtrPtys as ctrPty}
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

	<section class="w-100">
		<div class="w-v100">
			<button
				type="button"
				class="but-bl"
				disabled={false}
				onclick={()=>(document.getElementById("operManualAllCompanys") as HTMLDialogElement)?.close()}
			>
				{t('Ope_ManInp_24')} <!-- Закрыть окно | Close window -->
			</button>
		</div>
	</section>
</dialog>


<dialog
	class="dial-gor"
	id="OperManualNewCtrptyDialog"
>
	<div class="w-v40">
		<label class="label-close" for="operManualNewCtrPryInn">
			{t('Ope_ManInp_25')} <!-- Инн организации | Organization TIN -->
		</label>
		<input
			class="input-ye"
			id="operManualNewCtrPryInn"
			type="text"
			placeholder={t('Ope_ManInp_26') /* 10 | 12 цифр | 10 | 12 digits */}
			bind:value={compInn.value}
			class:input-error={!compInn.isValid}
		/>
	</div>

	<div class="w-v40">
		<label class="label-close" for="operManualNewCtrPryKpp">
			{t('Ope_ManInp_27')} <!-- Кпп орназизации | Organization KPP -->
		</label>
		<input
			class="input-ye"
			id="operManualNewCtrPryKpp"
			type="text"
			placeholder={t('Ope_ManInp_28') /* 10 | 12 цифр | 10 | 12 digits */}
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
			{t('Ope_ManInp_29')} <!-- Добавить нового контрагента | Add new counterparty -->
		</button>
	</div>
</dialog>


<dialog 
	class="dial-ver"
	id="OperManualAllContracts"
>
	<section class="w-100">
		<span class="w-v100 t-fill x-ce">{t('Ope_ManInp_30')}</span> <!-- Выберите договор | Select contract -->
	</section>
	{#each curOper.allPossContracts as contract}
		<section class="w-100">
			<div class="w-g100">
				<button
					type="button"
					class="but-ye"
					onclick={()=>changeContract(contract)}
				>
					<span class="t-fill x-ce" use:fitText></span>
					{curOper.anyContractStr(contract)}
				</button>
			</div>
		</section>
	{/each}

</dialog>

<dialog
	class="dial-ver"
	id="OperManualNewContractDialgo"
>
	<div class="w-100">
		<g4 class="w-g100 t-fill x-ce">Введите данные нового договора</g4>
	</div>
	
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrNum">
				{t('Ope_ManInp_31')} <!-- Номер договора | Contract number -->
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrNum"
				bind:value={curOper.newContrData.contractNum.value}
				placeholder={t('Ope_ManInp_32') /* Строка до 50 знаков | String up to 50 characters */}
				class:input-error={!curOper.newContrData.contractNum.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrDate">
				{t('Ope_ManInp_33')} <!-- Дата договора | Contract date -->
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrDate"
				bind:value={curOper.newContrData.contractDate.value}
				placeholder="00.00.0000"
				class:input-error={!curOper.newContrData.contractDate.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrTittle">
				{t('Ope_ManInp_34')} <!-- Название договора | Contract name -->
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrTittle"
				bind:value={curOper.newContrData.contractTitle.value}
				placeholder={t('Ope_ManInp_35') /* Строка до 50 знаков | String up to 50 characters */}
				class:input-error={!curOper.newContrData.contractTitle.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrStFDate">
				{t('Ope_ManInp_36')} <!-- Дата начала | Start date -->
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrStFDate"
				bind:value={curOper.newContrData.contractStDate.value}
				placeholder="00.00.0000"
				class:input-error={!curOper.newContrData.contractStDate.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrEndFDate">
				{t('Ope_ManInp_37')} <!-- Дата окончания | End date -->
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrEndFDate"
				bind:value={curOper.newContrData.contractEndDate.value}
				placeholder="00.00.0000"
				class:input-error={!curOper.newContrData.contractEndDate.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrCurrency">
				{t('Ope_ManInp_38')} <!-- Валюта договора | Contract currency -->
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrCurrency"
				bind:value={curOper.newContrData.contractCurrency.value}
				placeholder={t('Ope_ManInp_39') /* РУБ | RUB */}
				class:input-error={!curOper.newContrData.contractCurrency.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContramnt">
				{t('Ope_ManInp_40')} <!-- Сумма договора | Contract amount -->
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContramnt"
				bind:value={curOper.newContrData.contractTotAmnt.value}
				placeholder={t('Ope_ManInp_41') /* Сумма в валюте договора | Amount in contract currency */}
				class:input-error={!curOper.newContrData.contractTotAmnt.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrDeffDays">
				{t('Ope_ManInp_42')} <!-- Рассрочка в днях | Installment period in days -->
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrDeffDays"
				bind:value={curOper.newContrData.contractDefDays.value}
				placeholder={t('Ope_ManInp_43') /* Количество дней | Number of days */}
				class:input-error={!curOper.newContrData.contractDefDays.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrDescr">
				{t('Ope_ManInp_44')} <!-- Описание договора | Contract description -->
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrDescr"
				bind:value={curOper.newContrData.contractDescr.value}
				placeholder={t('Ope_ManInp_45') /* Количество дней | Number of days */}
				class:input-error={!curOper.newContrData.contractDescr.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<button 
				class="but-ye"
				type="button"
				onclick={cmdAddNewContract}
				disabled={!curOper.isNewContractValid || isNewContractPushed}
			>
				{t('Ope_ManInp_46')} <!-- Добавить договор | Add contract -->
			</button>
		</div>
	</div>
</dialog>