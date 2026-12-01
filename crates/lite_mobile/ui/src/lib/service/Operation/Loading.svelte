<script lang='ts'>
    import {operStep} from '$lib/models/Operation/OperationManager.svelte';
    import type {OperationStep} from '$lib/models/rustModels/OperationStep';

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


<div class='w-100'>
	<div class='w-v100'>
		<button
			type='button'
			class='but-bl'
			onclick={goToStatementParser}
			disabled={isPushedStatementParser}
		>
			<span>
				Загрзить проводки из банковской выписки
			</span>
		</button>
	</div>
</div>

<div class='w-100'>
	<div class='w-v100'>
		<button
			type='button'
			class='but-bl'
			onclick={goToManualInput}
			disabled={isPushedManualInput}
		>
			<span>
				Создать проводки вручную
			</span>
		</button>
	</div>
</div>

<div class='w-100'>
	<div class='w-v100'>
		<button
			type='button'
			class='but-bl'
			onclick={goToNewBankAcc}
			disabled={isPushedManualInput}
		>
			<span>
				Добавить расчетный счет
			</span>
		</button>
	</div>
</div>






