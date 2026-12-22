<script lang='ts'>
    import {operStep} from '$lib/models/Operation/OperationManager.svelte';
    import type {OperationStep} from '$lib/models/rustModels/OperationStep';
	import {t} from "$lib/models/Lang";
	
    let isPushedStatementParser = $state(false);
    let isPushedManualInput = $state(false);
	let isPushedNewBankAcc = $state(false);

    function goToStatementParser () {
		if (isPushedStatementParser) {return;}
        isPushedStatementParser = true;
        const next_step: OperationStep = {StatementLoader: {text: "StatementParser"}};
        isPushedStatementParser = false;
        operStep.step = next_step;
    }

    function goToManualInput() {
		if (isPushedManualInput) {return;}
        isPushedManualInput = true;
        const next_step: OperationStep = {ManualInput: {text: "ManualInput"}};
        isPushedManualInput = false;
        operStep.step = next_step;
    }

	function goToNewBankAcc() {
		if (isPushedNewBankAcc) {return;}
		isPushedNewBankAcc = true;
		const next_step: OperationStep = {AccInput: {text: 'AccInput'}};
		isPushedNewBankAcc = false;
		operStep.step = next_step;
	}
</script>


<div class="w-100">
	<div class="w-v100">
		<button
			type="button"
			class="but-bl"
			onclick={goToStatementParser}
			disabled={isPushedStatementParser}
		>
			<span>
				{t('Ope_Loa_0')} <!-- Загрзить проводки из банковской выписки | Upload entries from bank statement -->
			</span>
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v100">
		<button
			type="button"
			class="but-bl"
			onclick={goToManualInput}
			disabled={isPushedManualInput}
		>
			<span>
				{t('Ope_Loa_1')} <!-- Создать проводки вручную | Create entries manually -->
			</span>
		</button>
	</div>
</div>

<div class="w-100">
	<div class="w-v100">
		<button
			type="button"
			class="but-bl"
			onclick={goToNewBankAcc}
			disabled={isPushedManualInput}
		>
			<span>
				{t('Ope_Loa_2')} <!-- Добавить расчетный счет | Add settlement account -->
			</span>
		</button>
	</div>
</div>






