import type { AuthStep } from '$lib/models/rustModels/AuthStep';
import type { AuthInfo } from '$lib/models/rustModels/AuthInfo';

import {AuthStepType} from "$lib/models/Auth/AuthValues";
import {authDict} from "$lib/models/Auth/AuthLang";

import {FieldValidator} from "$lib/models/Auth/FieldValidator.svelte";

import { pageManager } from '../MainManager/MainManager.svelte';

import CallIn from "$lib/service/Auth/CallIn.svelte";
import Loading from "$lib/service/Auth/Loading.svelte";
import NickName from "$lib/service/Auth/NickName.svelte";
import Password from "$lib/service/Auth/PassWord.svelte";
import RegisterStep1 from "$lib/service/Auth/RegisterStep1.svelte";
import RegisterStep1Duplicate from '$lib/service/Auth/RegisterStep1Duplicate.svelte';
import RegisterStep1Success from '$lib/service/Auth/RegisterStep1Success.svelte';
import RegisterStep2 from "$lib/service/Auth/RegisterStep2.svelte";
import TryLater from "$lib/service/Auth/TryLater.svelte";

import { invoke } from '@tauri-apps/api/core';


class SvelteAuthStep {
    private _step = $state<AuthStep>({
        Loading: { 
            text: "LoadingInfo"
        }
    });

	get step() {return this._step;}

	set step(nextStep: AuthStep) {
		if (AuthStepType.SuccessShort in nextStep) {
			this.data.password.value = "";
			const nextStep: AuthStep = {Loading: {text: 'LoadingInfo'}}
            this._step = nextStep;
			pageManager.Page = null;
			return;
        }

		this._step = nextStep;
	}

    reset() {
        const nextStep: AuthStep = {Loading: {text: 'LoadingInfo'}}
        this.step = nextStep; 
    }

    get isAuthorized() {
        return AuthStepType.SuccessShort in this._step;
    }

    data = $state({
        surName: new FieldValidator("SurName", ""),
        firstName: new FieldValidator("FirstName", ""),
        midName: new FieldValidator("MidName", ""),
        persInn: new FieldValidator("PersInn", ""),
        snils: new FieldValidator("Snils", ""),
        compInn: new FieldValidator("CompInn", ""),
        kpp: new FieldValidator("Kpp", ""),
        password: new FieldValidator("Password", ""),
        phone: new FieldValidator("Phone", ""),
        email: new FieldValidator("Email", ""),
    })

    nick_names = $state<string[]>([]);

    get currentText(): string {
		const key = Object.keys(this._step)[0];
		const info: AuthInfo = (this._step as any)[key]?.text ?? 'Nothing';
		return authDict[pageManager.lang][info] ?? '';
	}

	set currentText(value: AuthInfo) {
		const key = Object.keys(this._step)[0];
		if (!key) return;

		this._step = { 
			...this._step, 
			[key]: { 
				...(this._step as any)[key],
				text: value 
			} 
		};
	}

    get getPage() {
        const step = this.step;
        if (AuthStepType.CallIn in step) {
            return CallIn
        } else if (AuthStepType.Loading in step) {
            return Loading
        } else if (AuthStepType.NickName in step) {
            return NickName
        } else if (AuthStepType.Password in step) {
            return Password
        } else if (AuthStepType.RegisterStep1 in step) {
            return RegisterStep1
        } else if (AuthStepType.RegisterStep1Duplicate in step) {
            return RegisterStep1Duplicate
        } else if (AuthStepType.RegisterStep1Success in step) {
            return RegisterStep1Success
        } else if (AuthStepType.RegisterStep2 in step) {
            return RegisterStep2
        } else {
            return TryLater
        }
    }

    async init() {
        try {
            const names = await invoke<string[]>('cmd_get_nick_names');
            this.nick_names = names;

            const nextStep = await invoke<AuthStep>("cmd_is_state_active_init");
            
            this.step = nextStep;

        } catch (error) {
            console.error("Ошибка инициализации в синглтоне:", error);
			const nextStep: AuthStep = {TryLater: { text: "ClientApiSystemError" }}
            this.step = nextStep;
        }
    }

    async updateNickNames() {
        try {
            const names = await invoke<string[]>('cmd_get_nick_names');
            this.nick_names = names;
        } catch (error) {
            console.error("Не удалось обновить никнеймы:", error);
        }
    }

	async loadUser1() {
		try {
			await Promise.all([
				this.data.surName.asyncSet("Руководитель"),
				this.data.firstName.asyncSet("Иван"),
				this.data.midName.asyncSet("Иванович"),
				this.data.persInn.asyncSet("161101510882"),
				this.data.snils.asyncSet("11021217665"),
				this.data.compInn.asyncSet("161101510882"),
				this.data.kpp.asyncSet("0"),
				this.data.phone.asyncSet("+79173949166"),
				this.data.email.asyncSet("Oreolkazan@gmail.com"),
			])
		} catch(err) {
			let err_step: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
			console.error("operStep.loadUser1 FAILED, err = ", err);
			currAuthStep.step = err_step;	
		}
	}

	async loadUser2() {
		try {
			await Promise.all([
				this.data.surName.asyncSet("Сотрудник"),
				this.data.firstName.asyncSet("Петр"),
				this.data.midName.asyncSet("Петрович"),
				this.data.persInn.asyncSet("161101511050"),
				this.data.snils.asyncSet("12233162502"),
				this.data.compInn.asyncSet("161101510882"),
				this.data.kpp.asyncSet("0"),
				this.data.phone.asyncSet("+79173949166"),
				this.data.email.asyncSet("Oreolkazan@gmail.com"),
			])
		} catch(err) {
			let err_step: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
			console.error("operStep.loadUser1 FAILED, err = ", err);
			currAuthStep.step = err_step;	
		}
	}

}

export const currAuthStep = new SvelteAuthStep();