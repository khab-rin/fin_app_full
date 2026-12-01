import { invoke } from "@tauri-apps/api/core";

import { FieldValidator } from "../Auth/FieldValidator.svelte";
import { MchdStepType } from "./MchdValues";
import { mchdDict } from "./MchdLang";

import type {MchdStep} from "$lib/models/rustModels/MchdStep";
import type {MchdInfo} from "$lib/models/rustModels/MchdInfo";
import type {HomePowerInfo} from "$lib/models/rustModels/HomePowerInfo";
import type { HomeMchdPower } from "../rustModels/HomeMchdPower";

import { pageManager } from "../MainManager/MainManager.svelte";

import BTBMchd from "$lib/service/Mchd/BTBMchd.svelte"; 
import FnsMchd from "$lib/service/Mchd/FnsMchd.svelte";
import HomeMchd from "$lib/service/Mchd/HomeMchd.svelte";
import LendMchd from "$lib/service/Mchd/LendMchd.svelte";
import Loading from "$lib/service/Mchd/Loading.svelte";
import SaveXmlDocFiles from "$lib/service/Mchd/SaveXmlDocFiles.svelte";
import ShowPowers from "$lib/service/Mchd/ShowPowers.svelte";
import SuccessRegisterMchd from "$lib/service/Mchd/SuccessRegisterMchd.svelte";
import TryLater from "$lib/service/Mchd/TryLater.svelte";
import WrongData from "$lib/service/Mchd/WrongData.svelte";


class MchdManager {
    private _step = $state<MchdStep>({
        Loading: {text: "Loading"}
    });

	get step() {return this._step}
	set step(nextStep: MchdStep) {
		this._step = nextStep;
	}

    data = $state({
        PoaNumber: new FieldValidator("String1_50", ""),
        PoaEndDate: new FieldValidator("Date", ""),
        taxOrgIdent: new FieldValidator("Digits4_4", ""),

        managerTitle: new FieldValidator("String1_255", ""),
        managerSurName: new FieldValidator("SurName", ""),
        managerFirstName: new FieldValidator("FirstName", ""),
        managerMidName: new FieldValidator("MidName", ""),
        managerBirthDay: new FieldValidator("Date", ""),
        managerSnils: new FieldValidator("Snils", ""),
        managerInn: new FieldValidator("PersInn", ""),
        managerIsCitizen: new FieldValidator("IsCitizen", ""),

        userSurName: new FieldValidator("SurName", ""),
        userFirstName: new FieldValidator("FirstName", ""),
        userMidName: new FieldValidator("MidName", ""),
        userBirthDay: new FieldValidator("Date", ""),
        userGender: new FieldValidator("Gender", ""),
        userSnils: new FieldValidator("Snils", ""),
        userInn: new FieldValidator("PersInn", ""),
        userPassportNumber: new FieldValidator("PasspRfNumber", ""),
        userPassportIssueDate: new FieldValidator("Date", ""),
        userPassportIssueer: new FieldValidator("String1_4000", ""),
        userPassportUssuerCode: new FieldValidator("String7_7", ""),
        userIsCitizen: new FieldValidator("IsCitizen", ""),
    })

    get currentText(): string {
		const key = Object.keys(this._step)[0];
		const info: MchdInfo = (this._step as any)[key]?.text ?? 'Nothing';
		return mchdDict[pageManager.lang][info] ?? '';
	}

	set currentText(value: MchdInfo) {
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
        if (MchdStepType.BTBMchd in step) {
            return BTBMchd
        } else if (MchdStepType.FnsMchd in step) {
            return FnsMchd
        } else if (MchdStepType.HomeMchd in step) {
            return HomeMchd
        } else if (MchdStepType.LendMchd in step) {
            return LendMchd
        } else if (MchdStepType.Loading in step) {
            return Loading
        } else if (MchdStepType.SaveXmlDocFiles in step) {
            return SaveXmlDocFiles
        } else if (MchdStepType.ShowPowers in step) {
            return ShowPowers
        } else if (MchdStepType.SuccessRegisterMchd in step) {
            return SuccessRegisterMchd
        } else if (MchdStepType.TryLater in step) {
            return TryLater
        } else if (MchdStepType.WrongData in step) {
            return WrongData
        } else {
            return null
        }
    }

    async get_power_info(power: HomeMchdPower) {
        try {
            return await invoke<HomePowerInfo>("cmd_get_power_info", { power: power })
        } catch(err) {
            console.log("function get_power_info FAILED BY cmd_get_power_info, err = ", err);
        }
    }

	reload() {
		this.step = {Loading: {text: "Loading"}};
	}

	async loadUser1() {
		try {
			await Promise.all([
				this.data.PoaNumber.asyncSet("1"),
				this.data.PoaEndDate.asyncSet("30.10.2028"),
				this.data.taxOrgIdent.asyncSet("1655"),

				this.data.managerTitle.asyncSet("Директор"),
				this.data.managerSurName.asyncSet("Руководитель"),
				this.data.managerFirstName.asyncSet("Иван"),
				this.data.managerMidName.asyncSet("Иванович"),
				this.data.managerBirthDay.asyncSet("01.01.2000"),
				this.data.managerSnils.asyncSet("11021217665"),
				this.data.managerInn.asyncSet("161101510882"),
				this.data.managerIsCitizen.asyncSet("1"),

				this.data.userSurName.asyncSet("Сотрудник"),
				this.data.userFirstName.asyncSet("Петр"),
				this.data.userMidName.asyncSet("Петрович"),
				this.data.userBirthDay.asyncSet("01.01.2000"),
				this.data.userGender.asyncSet("1"),
				this.data.userSnils.asyncSet("12233162502"),
				this.data.userInn.asyncSet("161101511050"),
				this.data.userPassportNumber.asyncSet("1234567890"),
				this.data.userPassportIssueDate.asyncSet("01.01.2000"),
				this.data.userPassportIssueer.asyncSet("Отделением УФМС г. Казани"),
				this.data.userPassportUssuerCode.asyncSet("160-000"),
				this.data.userIsCitizen.asyncSet("1"),

			])
		} catch(err) {
			let err_step: MchdStep = {TryLater: {text: "ClientServiceError"}};
			console.error("operStep.loadUser1 FAILED, err = ", err);
			currentMchdStep.step = err_step;	
		}
	}

}

export const currentMchdStep = new MchdManager;