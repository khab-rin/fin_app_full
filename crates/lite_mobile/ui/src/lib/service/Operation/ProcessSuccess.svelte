<script lang='ts'>
	import { onMount } from "svelte";

	import type { OperationStep } from "$lib/models/rustModels/OperationStep";
	import { OperationType } from "$lib/models/Operation/OperationValues";
	import { operStep } from "$lib/models/Operation/OperationManager.svelte";
	import {t} from "$lib/models/Lang";
	
	let count = 0;

	onMount(() => {
		if (OperationType.ProcessSuccess in operStep.step) {
			count = operStep.step.ProcessSuccess.count
		} else {
			let nextStep: OperationStep = {TryLater: {text:"ClientApiSystemError"}};
			operStep.step = nextStep;
		}
	})
</script>

<span>
	{t('Ope_ProSuc_0')} {count} {t('Ope_ProSuc_1')} <!-- Успешно обработано - | Successfully processed - ; операций | transactions -->
</span>