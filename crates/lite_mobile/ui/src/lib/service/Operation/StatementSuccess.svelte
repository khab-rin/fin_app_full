

<script lang='ts'>
	import {onMount} from 'svelte';
	import {invoke} from '@tauri-apps/api/core';
	import {dialogBackdrop} from '$lib/rules/dialogBorders'

	import {fitText} from '$lib/rules/text';
	import { FieldValidator } from '$lib/models/Auth/FieldValidator.svelte';
	import {operStep} from '$lib/models/Operation/OperationManager.svelte';
	import { OperationType } from '$lib/models/Operation/OperationValues';
	import { StateProcessor } from '$lib/models/Operation/StatementProcessor.svelte';
	import type { Company } from '$lib/models/rustModels/Company';
	import type { Contract } from '$lib/models/rustModels/Contract';
	import type { OperationStep } from '$lib/models/rustModels/OperationStep';
	import {t} from "$lib/models/Lang";
	
	let processor = new StateProcessor;

	let compInn = new FieldValidator('CompInn', '');
	let kpp = new FieldValidator('Kpp', '');
	let changeCtrptyPushed = $state(false);

	let isNewContractPushed = $state(false);

	function openModal(id: string) {
		(document.getElementById(id) as HTMLDialogElement)?.showModal();
	}

	function closeModal(id: string) {
		(document.getElementById(id) as HTMLDialogElement)?.close();
	}


	function changeContract(id: string, contract: Contract) {
		processor.curOper?.changeContract(contract);
		closeModal(id);
	}

	async function selectCtrPty(id: string, ctrPty: Company) {
		closeModal(id);
		if (processor == null || processor.curOper == null) {return;}
		await processor.curOper.selectCtrPty(ctrPty);
	}

	let isProcessOperationsPushed = $state(false);

	async function cmdAddNewContract(id: string) {
		if (isNewContractPushed) return;
		try {
			isNewContractPushed = true;
			await processor.curOper?.cmdAddNewContract();
			closeModal(id);
			isNewContractPushed = false;

		} catch(err) {
			const next_step: OperationStep = {
				TryLater:{text:"ClientApiSystemError"}
			}
			console.error("cmdAddNewContract FAILED, err = ", err);
			isNewContractPushed = false;
			closeModal(id);
			operStep.step = next_step;
		}
	}

	async function changeCtrpty(id: string) {
		if (processor == null || processor.curOper == null) {return}
		if (changeCtrptyPushed || !kpp.isValid || !compInn.isValid) {return;}
		changeCtrptyPushed = true;
		try {
			await processor.curOper.cmdChangeCtrPty(compInn.value, kpp.value);
			closeModal(id);
			changeCtrptyPushed = false;

		} catch(err) {
			const next_step: OperationStep = {
				TryLater:{text:"ClientApiSystemError"}
			}
			console.error("cmdChangeCtrPty FAILED, err = ", err);
			changeCtrptyPushed = false;
			closeModal(id);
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
			const next_step: OperationStep = {TryLater: {text: "ClientApiSystemError"}};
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
					text: "ClientApiSystemError"
				}
			};
			console.error('System Logic Error, wrong current step');
			operStep.step = next_step;
		}
	})
</script>

{#if processor}
	<section class="w-100">
		<p class="x-self-c x-cont-c with-info">
			{t('Ope_StaSuc_0')} {processor.unProcceed}
		</p>
	</section>
{/if}

{#if processor && processor.curOper}
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="operStatSuccCtrPtyName">
				{t('Ope_StaSuc_1')}
			</label>
			<input
				class="input-gr"
				type="text"
				id="operStatSuccCtrPtyName"
				disabled={true}
				placeholder={t('Ope_StaSuc_2')}
				value={processor.curOper.ctrPty?.metadata.comp_name?.short_egrul_name ?? ""}
			/>
		</div>
	</div>
	
	<div class="w-100">
		<div class="w-v100">
			<button 
				type="button"
				class="but-ye"
				disabled={false}
				onclick={()=>openModal("OperStatSuccNewCtrptyDialog")}
				id="OperStatSuccChangCtrty"
			>	
				<span>
					{t('Ope_StaSuc_3')}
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
				onclick={()=>openModal("operStateSuccAllCompanys")}
				id="OperStatSuccChangCtrty"
			>	
				<span class="t-but">
					{t('Ope_StaSuc_4')}
				</span>
				
			</button>
		</div>	
	</div>

	<div class=w-100>
		<div class="w-v50">
			<label class="label-close" for="operStatSuccDebet">
				{t('Ope_StaSuc_5')} {processor.curOper.debetStr}
			</label>
			<input
				class = "input-gr"
				type="text"
				id="operStatSuccDebet"
				bind:value={processor.curOper.data.debet.value}
				disabled={false}
				placeholder={t('Ope_StaSuc_6')}
				class:input-error={!processor.curOper.data.debet.isValid}
			/>
		</div>

		<div class="w-v50">
			<label class="label-close" for="operStatSuccCredit">
				{t('Ope_StaSuc_7')} {processor.curOper.creditStr}
			</label>
			<input
				class = "input-gr"
				type="text"
				id="operStatSuccCredit"
				bind:value={processor.curOper.data.credit.value}
				disabled={false}
				placeholder={t('Ope_StaSuc_8')}
				class:input-error={!processor.curOper.data.credit.isValid ||
					!processor.curOper.isCompare
				}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v50">
			<label class="label-close" for="operStatSuccAmnt">
				{t('Ope_StaSuc_9')}
			</label>
			<input
				class = "input-gr"
				type="text"
				id="operStatSuccAmnt"
				bind:value={processor.curOper.data.amount.value}
				disabled={false}
				placeholder={t('Ope_StaSuc_10')}
				class:input-error={!processor.curOper.data.amount.isValid}
			/>
		</div>

		<div class="w-v100">
			<label class="label-close" for="operStatSuccOperDate">
				{t('Ope_StaSuc_11')}
			</label>
			<input
				class="input-gr"
				type="text"
				id="operStatSuccOperDate"
				bind:value={processor.curOper.data.operDate.value}
				disabled={false}
				placeholder={t('Ope_StaSuc_12')}
				class:input-error={!processor.curOper.data.operDate.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="operStatSuccContrInfo">
				{t('Ope_StaSuc_13')}
			</label>
			<input
				class="input-gr"
				type="text"
				id="operStatSuccContrInfo"
				disabled={true}
				placeholder={t('Ope_StaSuc_14')}
				bind:value={processor.curOper.contrStr}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<button 
				type="button"
				class="but-ye"
				disabled={false}
				onclick={()=>openModal("OperStatSeccNewContractDialog")}
			>
				<span class="t-fill" use:fitText>
					{t('Ope_StaSuc_15')}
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
				onclick={()=>openModal("operStatSuccContrDial")}
			>
				<span class="t-fill" use:fitText>
					{t('Ope_StaSuc_16')}
				</span>
			</button>
		</div>
	</div>

	<section class="w-100">
		<div class="w-v100">
			<label class="label-close" for="StateSuccIsDupl">
				{t('Ope_StaSuc_17')}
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

	<section class="w-100">
		<div class="w-v100">
			<label class="label-close" for="operStatSuccComment">
				{t('Ope_StaSuc_18')}
			</label>
			<p class="x-self-l x-cont-l t-fill" use:fitText id="operStatSuccComment">
				{processor.curOper.comment}
			</p>
		</div>
	</section>

	<section class="w-100">
		<div class="w-v100">
			<button
				type="button"
				class="but-gr"
				id="StateSuccProcessBut"
				onclick={() => processor.makeRust()}
				disabled={!processor.curOper.isValid}
			>
				{t('Ope_StaSuc_19')}
			</button>
		</div>
	</section>
		
	<section class="w-100">
		<div class="w-v50">
			<button
				type="button"
				class="but-pu"
				onclick={() => processor.prev()}
			>
				{t('Ope_StaSuc_20')}
			</button>
		</div>

		<div class="w-v50">
			<button
				type="button"
				class="but-pu"
				onclick={() => processor.next()}
			>
				{t('Ope_StaSuc_21')}
			</button>
		</div>
	</section>
{/if}


{#if (processor && processor.unProcceed == 0)}
	<section class="w-100">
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
						{t('Ope_StaSuc_23')}
					</span>
				{:else}
					{t('Ope_StaSuc_22')}
				{/if}
				
			</button>
		</div>
	</section>
{/if}

<dialog 
	class="dial-t-l" 
	id="operStatSuccContrDial"
	onclick={dialogBackdrop}
>
	<div class="w-100">
		<span class="w-v100">
			{t('Ope_StaSuc_24')}
		</span>
	</div>
	{#if processor && processor.curOper}
		{#each processor.curOper?.allPossContracts as contract}
			<div class="w-100">
				<div class="w-v100">
					<button
						class="but-ye"
						type="button"
						onclick={()=>changeContract("operStatSuccContrDial", contract)}
					>
						<span class="x-self-c t-fill" use:fitText>
							{processor.curOper.anyContractStr(contract)}
						</span>
					</button>
				</div>
			</div>
		{/each}
	{/if}

	{#if processor && processor.curOper?.allCtrPtys}
		{#if processor.curOper.allPossContracts.length == 0}
			<div class="w-100">
				<span class="x-self-c x-cont-c with-info">
					{t('Ope_StaSuc_25')}
				</span>
			</div>
		{/if}
	{/if}

	<div class="w-100">
		<div class="w-v100">
			<button
				class="but-ye"
				type="button"
				onclick={()=>closeModal("operStatSuccContrDial")}
			>
				<span class="x-self-c x-cont-c t-fill" use:fitText>
					{t('Ope_StaSuc_26')}
				</span>
			</button>
		</div>
	</div>
</dialog>

<dialog
	class="dial-t-l"
	id="OperStatSeccNewContractDialog"
	onclick={dialogBackdrop}
>
	
	<div class="w-100">
		<p class="x-self-c x-cont-c t-fill with-info">{t('Ope_StaSuc_27')}</p>
	</div>
	
	{#if processor && processor.curOper} 
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrNum">
					{t('Ope_StaSuc_28')}
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrNum"
					bind:value={processor.curOper.newContrData.contractNum.value}
					placeholder={t('Ope_StaSuc_29')}
					class:input-error={!processor.curOper.newContrData.contractNum.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrDate">
					{t('Ope_StaSuc_30')}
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
					{t('Ope_StaSuc_31')}
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrTittle"
					bind:value={processor.curOper.newContrData.contractTitle.value}
					placeholder={t('Ope_StaSuc_32')}
					class:input-error={!processor.curOper.newContrData.contractTitle.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrStFDate">
					{t('Ope_StaSuc_33')}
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
					{t('Ope_StaSuc_34')}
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
					{t('Ope_StaSuc_35')}
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrCurrency"
					bind:value={processor.curOper.newContrData.contractCurrency.value}
					placeholder={t('Ope_StaSuc_36')}
					class:input-error={!processor.curOper.newContrData.contractCurrency.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContramnt">
					{t('Ope_StaSuc_37')}
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContramnt"
					bind:value={processor.curOper.newContrData.contractTotAmnt.value}
					placeholder={t('Ope_StaSuc_38')}
					class:input-error={!processor.curOper.newContrData.contractTotAmnt.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrDeffDays">
					{t('Ope_StaSuc_39')}
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrDeffDays"
					bind:value={processor.curOper.newContrData.contractDefDays.value}
					placeholder={t('Ope_StaSuc_40')}
					class:input-error={!processor.curOper.newContrData.contractDefDays.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<label class="label-close" for="OperManualNewContrDescr">
					{t('Ope_StaSuc_41')}
				</label>
				<input
					type="text"
					class="input-ye"
					id="OperManualNewContrDescr"
					bind:value={processor.curOper.newContrData.contractDescr.value}
					placeholder={t('Ope_StaSuc_42')}
					class:input-error={!processor.curOper.newContrData.contractDescr.isValid}
				/>
			</div>
		</div>
		<div class="w-100">
			<div class="w-v100">
				<button 
					class="but-ye"
					type="button"
					onclick={()=>cmdAddNewContract("OperStatSeccNewContractDialog")}
					disabled={isNewContractPushed || !processor.curOper.isNewContractValid || isNewContractPushed}
				>
					{#if isNewContractPushed}
						<span class="loading-content">
							<span class="loading-spinner"></span>
							{t('Ope_StaSuc_44')}
						</span>
					{:else}
						{t('Ope_StaSuc_43')}
					{/if}
					
				</button>
			</div>
		</div>
	{/if}
</dialog>

<dialog 
	class="dial-t-l"
	id="operStateSuccAllCompanys"
	onclick={dialogBackdrop}
>
	<div class="w-100">
		<p class="x-self-c x-cont-c with-info">
			{t('Ope_StaSuc_45')}
		</p>
	</div>
	{#if processor && processor.curOper}
		{#each processor.curOper.allCtrPtys as ctrPty}
			<div class="w-100">
				<div class="w-v100">
					<button
						type="button"
						class="but-ye"
						disabled={false}
						onclick={()=> selectCtrPty("operStateSuccAllCompanys", ctrPty)}

					>
						<span class="t-fill" use:fitText>
							{ctrPty.metadata.comp_name?.short_egrul_name ?? ""}
						</span>
					</button>
				</div>
			</div>	
		{/each}
	{/if}
	<div class="w-100">
		<div class="w-v100">
			<button
				type="button"
				class="but-ye"
				disabled={false}
				onclick={()=>closeModal("operStateSuccAllCompanys")}
			>
				{t('Ope_StaSuc_46')}
			</button>
		</div>
	</div>
</dialog>


<dialog
	class="dial-t-l"
	id="OperStatSuccNewCtrptyDialog"
	onclick={dialogBackdrop}
>
	<div class="w-100">
		<p class="x-self-c t-fill with-info">
			{t('Ope_StaSuc_47')}
		</p>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="operManualNewCtrPryInn">
				{t('Ope_StaSuc_48')}
			</label>
			<input
				class="input-ye"
				id="operManualNewCtrPryInn"
				type="text"
				placeholder={t('Ope_StaSuc_49')}
				bind:value={compInn.value}
				class:input-error={!compInn.isValid}
			/>
		</div>
	</div>
	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="operManualNewCtrPryKpp">
				{t('Ope_StaSuc_50')}
			</label>
			<input
				class="input-ye"
				id="operManualNewCtrPryKpp"
				type="text"
				placeholder={t('Ope_StaSuc_51')}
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
				onclick={() => changeCtrpty("OperStatSuccNewCtrptyDialog")}
			>
				{#if changeCtrptyPushed}
					<span class="loading-content">
						<span class="loading-spinner"></span>
						{t('Ope_StaSuc_53')}
					</span>
				{:else}
					{t('Ope_StaSuc_52')}
				{/if}
			</button>
		</div>
	</div>
</dialog>