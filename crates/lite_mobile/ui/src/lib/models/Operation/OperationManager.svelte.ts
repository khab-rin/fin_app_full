import {OperationType} from '$lib/models/Operation/OperationValues';
import { operationDict } from '$lib/models/Operation/OperationLang';

import type {OperationStep} from '$lib/models/rustModels/OperationStep';
import type { OperationInfo } from '../rustModels/OperationInfo';

import { pageManager } from '../MainManager/MainManager.svelte';


import AccInput from '$lib/service/Operation/AccInput.svelte';
import Loading from '$lib/service/Operation/Loading.svelte';
import ManualInput from '$lib/service/Operation/ManualInput.svelte';
import ProcessSuccess from '$lib/service/Operation/ProcessSuccess.svelte';
import StatementLoader from '$lib/service/Operation/StatementLoader.svelte';
import StatementSuccess from '$lib/service/Operation/StatementSuccess.svelte';
import TryLater from '$lib/service/Operation/TryLater.svelte';



class OperationManager {
    private _step = $state<OperationStep>({
        Loading: {text: "InitInfo"}
    });

	get step() {
		return this._step;
	}

	set step(next_step: OperationStep) {
		this._step = next_step;
	}

	get currentText(): string {
		const key = Object.keys(this._step)[0];
		const info: OperationInfo = (this._step as any)[key]?.text ?? 'Nothing';
		return operationDict[pageManager.lang][info] ?? '';
	}

	set currentText(value: OperationInfo) {
		const key = Object.keys(this._step)[0];
		if (!key) return;

		// Перезаписываем объект целиком, чтобы Svelte 5 увидел реактивность
		this._step = { 
			...this._step, 
			[key]: { 
				...(this._step as any)[key],
				text: value 
			} 
		};
	}

    get getPage() {

        if (OperationType.AccInput in this._step) {
            return AccInput
        } else if (OperationType.Loading in this._step) {
            return Loading
        } else if (OperationType.ManualInput in this._step) {
            return ManualInput
		} else if (OperationType.ProcessSuccess in this._step) {
			return ProcessSuccess
        } else if (OperationType.StatementLoader in this._step) {
            return StatementLoader
        } else if (OperationType.StatementSuccess in this._step) {
			return StatementSuccess
		} else {
            return TryLater
        }
    }

	reload() {
		this.step = {Loading: {text: "LoadingInfo"}};
	}
}

export const operStep = new OperationManager;