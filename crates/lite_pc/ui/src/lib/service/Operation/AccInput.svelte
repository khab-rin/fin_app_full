<script lang='ts'>
	import {invoke} from '@tauri-apps/api/core';

	import {t} from "$lib/models/Lang";
	import {FieldValidator} from '$lib/models/Auth/FieldValidator.svelte';
	import { operStep } from '$lib/models/Operation/OperationManager.svelte';

	import type { OperationStep } from '$lib/models/rustModels/OperationStep';

	let isNewAccPushed = $state(false);

	let bic = new FieldValidator('Bic', '');
	let rasAcc = new FieldValidator('RasAcc', '');

	async function addAcc() {
		if (!bic.isValid || !rasAcc.isValid || isNewAccPushed) {
			return;
		}

		isNewAccPushed = true;

		try {
			let data = {
                bic: bic.value,
                rasAcc: rasAcc.value
            };
			await invoke(
				"cmd_add_comp_bank_acc", data
			);
			isNewAccPushed = false;
		} catch(err) {
			let next_step: OperationStep = {TryLater: {text: "ClientApiSystemError"}};
			console.error("isNewAccPushed FAILED, err = ",err);
			operStep.step = next_step;
			isNewAccPushed = false;
		}
	}
</script>


<div class="w-40">
	<div class="w-v40">
		<label class="label-close" for="operAccBic">
			{t('Ope_AccInp_0')} <!-- Введите БИК | Enter BIC -->
		</label>
		<input
			type="text"
			class="input-gr"
			id="operAccBic"
			disabled={false}
			bind:value={bic.value}
			placeholder={t('Ope_AccInp_1') /* 9 цифр | 9 digits */}
			class:input-error={!bic.isValid}
		/>
	</div>
	

	<div class="w-v60">
		<label class="label-close" for="operAccInn">
			{t('Ope_AccInp_2')} <!-- Введите номер расчетного счета | Enter settlement account number -->
		</label>
		<input
			type="text"
			class="input-gr"
			id="operAccInn"
			disabled={false}
			bind:value={rasAcc.value}
			placeholder={t('Ope_AccInp_3') /* 20 цифр | 20 digits */}
			class:input-error={!rasAcc.isValid}
		/>
	</div>

</div>

<div class="w-40">
	<div class="w-v100">
		<button
			type="button"
			class="but-gr"
			disabled={!bic.isValid || !rasAcc.isValid || isNewAccPushed}
			onclick ={addAcc}
		>	
			{#if isNewAccPushed}
				<span class="loading-content">
					<span class="loading-spinner"></span>
					{t('Ope_AccInp_5')} <!-- Добавление | Adding -->
				</span>
			{:else}
				{t('Ope_AccInp_4')} <!-- Добавить расчетный счет | Add settlement account -->
			{/if}		
		</button>
	</div>
</div>



