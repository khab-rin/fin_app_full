<script lang='ts'>
	import {invoke} from '@tauri-apps/api/core';
	import {fitText} from '$lib/rules/text';
	import {dialogBackdrop} from '$lib/rules/dialogBorders';
	import {t} from "$lib/models/Lang";

	
	import { FieldValidator } from '$lib/models/Auth/FieldValidator.svelte';
	import { OperationSvelte } from '$lib/models/Operation/OperationSvelte.svelte';
	import {operStep} from '$lib/models/Operation/OperationManager.svelte';
	import type { OperationStep } from '$lib/models/rustModels/OperationStep';
	import type { Company } from '$lib/models/rustModels/Company';
	import type {Contract} from '$lib/models/rustModels/Contract';
	import { onMount } from 'svelte';
	import type { OperationDto } from '$lib/models/rustModels/OperationDto';


	let curOper = $state<OperationSvelte>(new OperationSvelte());
	let rustOperations: OperationDto[] = $state<OperationDto[]>([]);


	let changeCtrptyPushed = $state(false);
	let kpp = new FieldValidator('Kpp', '');
	let compInn = new FieldValidator('CompInn', '');

	let isNewContractPushed = $state(false);

	function openModal(id: string) {
		(document.getElementById(id) as HTMLDialogElement)?.showModal();
	}

	function closeModal(id: string) {
		(document.getElementById(id) as HTMLDialogElement)?.close();
	}

	async function changeCtrpty(id: string) {
		if (changeCtrptyPushed || !kpp.isValid || !compInn.isValid) {return;}
		changeCtrptyPushed = true;
		try {
			await curOper.cmdChangeCtrPty(compInn.value, kpp.value);
			closeModal(id);
			changeCtrptyPushed = false;
		} catch(err) {
			const next_step: OperationStep = {
				TryLater:{text: "ClientApiSystemError"}
			}
			console.error("cmdChangeCtrPty FAILED, err = ", err);
			closeModal(id);
			changeCtrptyPushed = false;
			operStep.step = next_step;
		}
	}

	async function selectCtrPty(id: string, ctrPty: Company) {
		await curOper.selectCtrPty(ctrPty);
		closeModal(id);
	}

	
	async function changeContract(id: string, contract: Contract) {
		await curOper.changeContract(contract);
		closeModal(id);
	}

	async function cmdAddNewContract(id: string) {
		if (isNewContractPushed) {
			closeModal(id);
			return;
		}
		if (!curOper.ctrPty) {
			operStep.currentText = "MissCtrptyForContract";
			closeModal(id);
			return;
		}
		isNewContractPushed = true;
		try {
			await curOper.cmdAddNewContract();
			isNewContractPushed = false;
			closeModal(id);
			isNewContractPushed = false;
		} catch(err) {
			const nextStep: OperationStep = {
				TryLater: {text: "ClientApiSystemError"}
			};
			isNewContractPushed = false;
			closeModal(id);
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

<div class="w-100">
	<div class="w-v100">
		<label class="label-close" for="operManualCtrPtyName">
			{t('Ope_ManInp_0')}
		</label>
		<input
			id="operManualCtrPtyName"
			class="input-gr"
			type="text"
			disabled={true}
			placeholder={t('Ope_ManInp_1')}
			value={curOper.ctrPty?.metadata.comp_name?.short_egrul_name ?? ""}
		/>
	</div>
</div>

<div class="w-100">
	<div class="w-v100">
		<button
			type="button"
			class="but-ye"
			disabled={false}
			onclick={()=>openModal("OperManInpNewCtrptyDialog")}
		>
			<span>
				{t('Ope_ManInp_2')}
			</span>
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v100">
		<button
			type="button"
			class="but-ye"
			disabled={false}
			onclick={()=>openModal("operManInpAllCompanys")}
		>	
			<span>
				{t('Ope_ManInp_3')}
			</span>
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v50">
		<label class="label-close" for="operManualDebet">
			{t('Ope_ManInp_4')} {curOper.debetStr}
		</label>
		<input
			class ="input-gr"
			type="text"
			id="operManualDebet"
			bind:value={curOper.data.debet.value}
			disabled={false}
			placeholder={t('Ope_ManInp_5')}
			class:input-error={!curOper.data.debet.isValid}
		/>
	</div>

	<div class="w-v50">
		<label class="label-close" for="operManualCred">
			{t('Ope_ManInp_6')} {curOper.creditStr}
		</label>
		<input
			class ="input-gr"
			type="text"
			id="operManualCred"
			bind:value={curOper.data.credit.value}
			disabled={false}
			placeholder={t('Ope_ManInp_7')}
			class:input-error={!curOper.data.credit.isValid}
		/>
	</div>
</div>

<div class="w-100">
	<div class="w-v50">
		<label class="label-close" for="operManualAmnt">
			{t('Ope_ManInp_8')}
		</label>
		<input
			class ="input-gr"
			type="text"
			id="operManualAmnt"
			bind:value={curOper.data.amount.value}
			disabled={false}
			placeholder={t('Ope_ManInp_9')}
			class:input-error={!curOper.data.amount.isValid}
		/>
	</div>
	<div class="w-v50">
		<label
			class="label-close" 
			for="OperManualOperDate"
		>
			{t('Ope_ManInp_10')}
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
</div>


<div class="w-100">
	<div class="w-v100">
		<label class="label-close" for="operManualContrInfo">{t('Ope_ManInp_11')}</label>
		<input
			class="input-gr"
			type="text"
			id="operManualContrInfo"
			disabled={true}
			placeholder={t('Ope_ManInp_12')}
			bind:value={curOper.contrStr}
		/>
	</div>
</div>

<div class="w-100">
	<div class="w-v50">
		<button
			type="button"
			class="but-ye"
			disabled={false}
			onclick={()=>openModal("operManInpContrDial")}
		>
			{t('Ope_ManInp_13')}
		</button>
	</div>

	<div class="w-v50">
		<button
			type="button"
			class="but-ye"
			disabled={false}
			onclick={()=>openModal("OperManInpNewContractDialog")}
		>
			{t('Ope_ManInp_14')}
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v50">
		<label
			class="label-close" 
			for="OperManuelDocType"
		>
			{t('Ope_ManInp_15')}
			<span class="input-tool" style="text-transform: none;" data-input-tool={t('Ope_ManInp_53')}>?</span>
		</label>
		<input
			type="text"
			class="input-gr"
			id="OperManuelDocType"
			placeholder={t('Ope_ManInp_16')}
			bind:value={curOper.data.docType.value}
			class:input-error={!curOper.data.docType.isValid}
		/>
	</div>

	<div class="w-v50">
		<label
			class="label-close" 
			for="OperManuelDocNum"
		>
			{t('Ope_ManInp_17')}
		</label>
		<input
			type="text"
			class="input-gr"
			id="OperManuelDocNum"
			placeholder={t('Ope_ManInp_18')}
			bind:value={curOper.data.docNum.value}
			class:input-error={!curOper.data.docNum.isValid}
		/>
	</div>
</div>

<div class="w-100">
	<div class="w-v50">
		<label
			class="label-close" 
			for="OperManuelDocDate"
		>
			{t('Ope_ManInp_19')}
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

	<div class="w-v50">
		<label class="label-close" for="OperManualIsDupl">
			{t('Ope_ManInp_20')}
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

<div class="w-100">
	<div class="w-v50">
		<button
			type="button"
			class="but-gr"
			disabled={!curOper.isValid || isAddOperationPushed}	
			onclick={addOperation}
		>
			{t('Ope_ManInp_21')}
		</button>
	</div>

	<div class="w-v50">
		<button
			type="button"
			class="but-gr"
			disabled={isProcessOperationsPushed}	
			onclick={cmdProcessOperations}
		>
			{t('Ope_ManInp_22')}
		</button>
	</div>
</div>


<dialog 
	class="dial-t-l" 
	id="operManInpContrDial"
	onclick={dialogBackdrop}
>
	<div class="w-100">
		<span class="x-self-c x-cont-c with-info">
			{t('Ope_ManInp_23')}
		</span>
	</div>

	{#each curOper.allPossContracts as contract}
		<div class="w-100">
			<div class="w-v100">
				<button
					class="but-ye"
					type="button"
					onclick={()=>changeContract("operManInpContrDial", contract)}
				>
					<span class="x-self-c x-cont-c t-fill" use:fitText>
						{curOper.anyContractStr(contract)}
					</span>
				</button>
			</div>
		</div>
	{/each}

	{#if curOper.allPossContracts.length == 0}
		<div class="w-100">
			<span class="x-self-c x-cont-c with-info">
				{t('Ope_ManInp_24')}
			</span>
		</div>
	{/if}

	<div class="w-100">
		<div class="w-v100">
			<button
				class="but-ye"
				type="button"
				onclick={()=>closeModal("operManInpContrDial")}
			>
				<span class="x-self-c x-cont-c t-fill" use:fitText>
					{t('Ope_ManInp_25')}
				</span>
			</button>
		</div>
	</div>
</dialog>

<dialog
	class="dial-t-l"
	id="OperManInpNewContractDialog"
	onclick={dialogBackdrop}
>
	
	<div class="w-100">
		<p class="x-self-c x-cont-c t-fill with-info">{t('Ope_ManInp_26')}</p>
	</div>
	
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrNum">
				{t('Ope_ManInp_27')}
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrNum"
				bind:value={curOper.newContrData.contractNum.value}
				placeholder={t('Ope_ManInp_28')}
				class:input-error={!curOper.newContrData.contractNum.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrDate">
				{t('Ope_ManInp_29')}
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
				{t('Ope_ManInp_30')}
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrTittle"
				bind:value={curOper.newContrData.contractTitle.value}
				placeholder={t('Ope_ManInp_31')}
				class:input-error={!curOper.newContrData.contractTitle.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrStFDate">
				{t('Ope_ManInp_32')}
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
				{t('Ope_ManInp_33')}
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
				{t('Ope_ManInp_34')}
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrCurrency"
				bind:value={curOper.newContrData.contractCurrency.value}
				placeholder={t('Ope_ManInp_35')}
				class:input-error={!curOper.newContrData.contractCurrency.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContramnt">
				{t('Ope_ManInp_36')}
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContramnt"
				bind:value={curOper.newContrData.contractTotAmnt.value}
				placeholder={t('Ope_ManInp_37')}
				class:input-error={!curOper.newContrData.contractTotAmnt.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrDeffDays">
				{t('Ope_ManInp_38')}
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrDeffDays"
				bind:value={curOper.newContrData.contractDefDays.value}
				placeholder={t('Ope_ManInp_39')}
				class:input-error={!curOper.newContrData.contractDefDays.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="OperManualNewContrDescr">
				{t('Ope_ManInp_40')}
			</label>
			<input
				type="text"
				class="input-ye"
				id="OperManualNewContrDescr"
				bind:value={curOper.newContrData.contractDescr.value}
				placeholder={t('Ope_ManInp_41')}
				class:input-error={!curOper.newContrData.contractDescr.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<button 
				class="but-ye"
				type="button"
				onclick={()=>cmdAddNewContract("OperManInpNewContractDialog")}
				disabled={isNewContractPushed || !curOper.isNewContractValid || isNewContractPushed}
			>
				{#if isNewContractPushed}
					<span class="loading-content">
						<span class="loading-spinner"></span>
						{t('Ope_ManInp_43')}
					</span>
				{:else}
					{t('Ope_ManInp_42')}
				{/if}
				
			</button>
		</div>
	</div>
</dialog>


<dialog 
	class="dial-t-l"
	id="operManInpAllCompanys"
	onclick={dialogBackdrop}
>
	<div class="w-100">
		<p class="x-self-c x-cont-c with-info">
			{t('Ope_ManInp_44')}
		</p>
	</div>

	{#each curOper.allCtrPtys as ctrPty}
		<div class="w-100">
			<div class="w-v100">
				<button
					type="button"
					class="but-ye"
					disabled={false}
					onclick={()=> selectCtrPty("operManInpAllCompanys", ctrPty)}

				>
					<span class="t-fill" use:fitText>
						{ctrPty.metadata.comp_name?.short_egrul_name ?? ""}
					</span>
				</button>
			</div>
		</div>	
	{/each}

	<div class="w-100">
		<div class="w-v100">
			<button
				type="button"
				class="but-ye"
				disabled={false}
				onclick={()=>closeModal("operManInpAllCompanys")}
			>
				{t('Ope_ManInp_45')}
			</button>
		</div>
	</div>
</dialog>


<dialog
	class="dial-t-l"
	id="OperManInpNewCtrptyDialog"
	onclick={dialogBackdrop}
>
	<div class="w-100">
		<p class="x-self-c t-fill with-info">
			{t('Ope_ManInp_46')}
		</p>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="operManualNewCtrPryInn">
				{t('Ope_ManInp_47')}
			</label>
			<input
				class="input-ye"
				id="operManualNewCtrPryInn"
				type="text"
				placeholder={t('Ope_ManInp_48')}
				bind:value={compInn.value}
				class:input-error={!compInn.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="operManualNewCtrPryKpp">
				{t('Ope_ManInp_49')}
			</label>
			<input
				class="input-ye"
				id="operManualNewCtrPryKpp"
				type="text"
				placeholder={t('Ope_ManInp_50')}
				bind:value={kpp.value}
				class:input-error={!kpp.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<button
				type="button"
				class="but-ye"
				disabled={changeCtrptyPushed || !compInn.isValid || !kpp.isValid}
				onclick={() => changeCtrpty("OperManInpNewCtrptyDialog")}
			>
				{#if changeCtrptyPushed}
					<span class="loading-content">
						<span class="loading-spinner"></span>
						{t('Ope_ManInp_52')}
					</span>
				{:else}
					{t('Ope_ManInp_51')}
				{/if}
			</button>
		</div>
	</div>
</dialog>