<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
	import {t} from "$lib/models/Lang";
    import { onMount } from "svelte";
    import { SvelteSet } from 'svelte/reactivity';
    import { currentMchdStep } from "$lib/models/Mchd/mchdManager.svelte"

    import type { HomeMchdPower } from "$lib/models/rustModels/HomeMchdPower";
    import type {MchdStep} from "$lib/models/rustModels/MchdStep";
    import type {MchdType} from "$lib/models/rustModels/MchdType";
	import {pageManager} from "$lib/models/MainManager/MainManager.svelte";


    let selectedPowers = new SvelteSet<HomeMchdPower>();
    let allPowers = $state<HomeMchdPower[]>([]);

    let firstDone = $derived(
        currentMchdStep.data.PoaNumber.isValid && 
        currentMchdStep.data.PoaEndDate.isValid &&
        currentMchdStep.data.taxOrgIdent.isValid);

    let secondDone = $derived(
        currentMchdStep.data.managerTitle.isValid &&
        currentMchdStep.data.managerSurName.isValid &&
        currentMchdStep.data.managerFirstName.isValid &&
        currentMchdStep.data.managerMidName.isValid &&
        currentMchdStep.data.managerBirthDay.isValid &&
        currentMchdStep.data.managerSnils.isValid &&
        currentMchdStep.data.managerInn.isValid &&
        currentMchdStep.data.managerIsCitizen.isValid);

    let thirdDone = $derived(
        currentMchdStep.data.userSurName.isValid &&
        currentMchdStep.data.userFirstName.isValid &&
        currentMchdStep.data.userMidName.isValid &&
        currentMchdStep.data.userBirthDay.isValid &&
        currentMchdStep.data.userGender.isValid &&
        currentMchdStep.data.userSnils.isValid &&
        currentMchdStep.data.userInn.isValid &&
        currentMchdStep.data.userPassportNumber.isValid &&
        currentMchdStep.data.userPassportIssueDate &&
        currentMchdStep.data.userPassportIssueer.isValid &&
        currentMchdStep.data.userPassportUssuerCode.isValid &&
        currentMchdStep.data.userIsCitizen.isValid);

    let forthDone = $derived(selectedPowers.size != 0);

    let allDone = $derived(firstDone && secondDone && thirdDone && forthDone)

    let firstStep = $state(true);
    let secondStep = $state(false);
    let thirdStep = $state(false);
    let forthStep = $state(false);
    let allPowersSelected = $derived(allPowers.length == selectedPowers.size);

    let isMainPushed = $state(false);

    function switchFirstStep() {
        firstStep = true;
        secondStep = false;
        thirdStep = false;
        forthStep = false;
    }

    function switchSecondStep() {
        if ( !firstDone ) {return;}
        firstStep = false;
        secondStep = true;
        thirdStep = false;
        forthStep = false;
    }

    function switchThirdStep() {
        if (!firstDone || !secondDone) {return;}
        firstStep = false;
        secondStep = false;
        thirdStep = true;
        forthStep = false;
    }

    function switchForthStep() {
        if (!firstDone || !secondDone || !thirdDone) {return;}
        firstStep = false;
        secondStep = false;
        thirdStep = false;
        forthStep = true;
    }

    async function loadPowers() {
        try {
            allPowers = await invoke<HomeMchdPower[]>("cmd_get_all_fns_powers");
        } catch(err) {
            console.error("Ошибка при получении полномочий:", err);
        }
    }

    function togglePower(tax_power: HomeMchdPower) {
        if (selectedPowers.has(tax_power)) {
            selectedPowers.delete(tax_power);
        } else {
            selectedPowers.add(tax_power);
        }
    }

    function selectAllPowers() {
        if (allPowersSelected) {
            selectedPowers.clear();
            allPowersSelected = false;
        } else {
            allPowers.forEach(p => selectedPowers.add(p));
            allPowersSelected = true;
        }
    }

    async function lendMchd() {
        if (isMainPushed || !allDone) {return}
		isMainPushed = true;
        let data = {
            poaNumber: currentMchdStep.data.PoaNumber.value,
            poaEndDate: currentMchdStep.data.PoaEndDate.value,
            taxOrgIdent: currentMchdStep.data.taxOrgIdent.value,

            managerTittle: currentMchdStep.data.managerTitle.value,
            managerSurName: currentMchdStep.data.managerSurName.value,
            managerFirstName: currentMchdStep.data.managerFirstName.value,
            managerMidName: currentMchdStep.data.managerMidName.value,
            managerBirthDay: currentMchdStep.data.managerBirthDay.value,
            managerSnils: currentMchdStep.data.managerSnils.value,
            managerInn: currentMchdStep.data.managerInn.value,
            managerIsCitizen: currentMchdStep.data.managerIsCitizen.value,

            userSurName: currentMchdStep.data.userSurName.value,
            userFirstName: currentMchdStep.data.userFirstName.value,
            userMidName: currentMchdStep.data.userMidName.value,
            userBirthDay: currentMchdStep.data.userBirthDay.value,
            userGender: currentMchdStep.data.userGender.value,
            userSnils: currentMchdStep.data.userSnils.value,
            userInn: currentMchdStep.data.userInn.value,
            userPassportNumber: currentMchdStep.data.userPassportNumber.value,
            userPassportIssueDate: currentMchdStep.data.userPassportIssueDate.value,
            userPassportIssueer: currentMchdStep.data.userPassportIssueer.value,
            userPassportUssuerCode: currentMchdStep.data.userPassportUssuerCode.value,
            userIsCitizen: currentMchdStep.data.userIsCitizen.value,
            mchdType: "FnsMchd" satisfies MchdType,
            powers: Array.from(selectedPowers)
        }

        try {
            const nextStep = await invoke<MchdStep>("cmd_make_xml_doc_files", {data: data});
			isMainPushed = false;
            currentMchdStep.step = nextStep;;
        } catch(err) {
            console.error("cmd_make_xml_doc_files FAILED, err = ", err);
            const nextStep: MchdStep = {TryLater: {text: "ClientServiceError"}};
			isMainPushed = false;
            currentMchdStep.step = nextStep;;
        }
    }

    onMount(() => {
        loadPowers();
    });
    
</script>

{#if firstStep}
	<section class="w-40">
		<div class="w-v33">
			<label class="label-close" for="PoaNumber">{t('Mch_FnsMch_0')}</label> <!-- Внутренний номер доверенности организации | Internal power of attorney number of the organization -->
			<input
				id="PoaNumber"
				type="text"
				bind:value={currentMchdStep.data.PoaNumber.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_1') /* строка до 50 знаков | string up to 50 characters */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.PoaNumber.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="PoaEndDate">{t('Mch_FnsMch_2')}</label> <!-- Дата до которой действует доверенность | Power of attorney expiration date -->
			<input
				id="PoaEndDate"
				type="text"
				bind:value={currentMchdStep.data.PoaEndDate.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_3') /* Введите дату в формаде дд.мм.гггг | Enter date in dd.mm.yyyy format */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.PoaEndDate.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="taxOrgIdent">
				{t('Mch_FnsMch_4')} <!-- 4-значный номер налоговой | 4-digit tax office code -->
				<span class="input-tool" data-input-tool="если вы уверены что не меняли место регистрации организации и в вашей налоговой не происходило слияний\разделений с момента регистрации вашей организации (ип), то это первые 4 цифры инн. В противном случае посмотрите этот код в сданной отчетности">?</span>
			</label>
			<input
				id="taxOrgIdent"
				type="text"
				bind:value={currentMchdStep.data.taxOrgIdent.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_5') /* Введите 4-значный номер налоговой в которой Вы подаете отчетность | Enter the 4-digit code of the tax office where you submit reports */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.taxOrgIdent.isValid}
			/>
		</div>
	</section>

	<div class="w-40">
		<button
			type="button"
			onclick={switchSecondStep}
			disabled={!firstDone}
			class="but-gr"
			id="mchd-tax-firstStep-button"
			
		>
			<span>
				{t('Mch_FnsMch_6')} <!-- Завершить 1 этап | Complete Stage 1 -->
			</span>

		</button>
	</div>

{/if}


{#if secondStep}
	<section class="w-66 x-self-l">
		<h5 class="w-v100 x-self-c x-ce t-fill">
			{t('Mch_FnsMch_7')} <!-- Заполните данные лица с правом действия без доверенности | Fill in the details of the person authorized to act without a power of attorney -->
		</h5>
	</section>

	<section class="w-60">
		<div class="w-v33">
			<label class="label-close" for="mamagerSurName">{t('Mch_FnsMch_8')}</label> <!-- Фамилия лица действующего без доверенности (руководителя организации) | Last name of the person acting without a power of attorney (head of the organization) -->
			<input
				id="mamagerSurName"
				type="text"
				bind:value={currentMchdStep.data.managerSurName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_9') /* Иванов | Ivanov */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerSurName.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="mamagerFirstName">{t('Mch_FnsMch_10')}</label> <!-- Имя лица действующего без доверенности (руководителя организации) | First name of the person acting without a power of attorney (head of the organization) -->
			<input
				id="mamagerFirstName"
				type="text"
				bind:value={currentMchdStep.data.managerFirstName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_11') /* Иван | Ivan */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerFirstName.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="managerMidName">{t('Mch_FnsMch_12')}</label> <!-- Отчество  лица действующего без доверенности (руководителя организации) | Middle name of the person acting without a power of attorney (head of the organization) -->
			<input
				id="managerMidName"
				type="text"
				bind:value={currentMchdStep.data.managerMidName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_13') /* Иванович | Ivanovich */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerMidName.isValid}
			/>
		</div>
	</section>

	<section class="w-40">
		<div class="w-v33">
			<label class="label-close" for="managerTitle">{t('Mch_FnsMch_14')}</label> <!-- Должность лица действующего без доверенности (руководителя организации) | Position of the person acting without a power of attorney (head of the organization) -->
			<input
				id="managerTitle"
				type="text"
				bind:value={currentMchdStep.data.managerTitle.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_15') /* Например: Директор | For example: Director */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerTitle.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="managerBirthDay">{t('Mch_FnsMch_16')}</label> <!-- Дата рождения лица действующего без доверенности (руководителя организации) | Date of birth of the person acting without a power of attorney (head of the organization) -->
			<input
				id="managerBirthDay"
				type="text"
				bind:value={currentMchdStep.data.managerBirthDay.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_17') /* дд.мм.гггг | dd.mm.yyyy */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerBirthDay.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="userIsCitizen">{t('Mch_FnsMch_18')}</label> <!-- Гражданство | Citizenship -->
			<select
				id="userIsCitizen"
				bind:value={currentMchdStep.data.managerIsCitizen.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerIsCitizen.value}
			>
				<option value="" disabled selected>{t('Mch_FnsMch_19')}</option> <!-- Выберите статус гражданства | Select citizenship status -->
				<option value="1">{t('Mch_FnsMch_20')}</option> <!-- 1 — Гражданин РФ | 1 — Russian Federation citizen -->
				<option value="2">{t('Mch_FnsMch_21')}</option> <!-- 2 — Иностранный гражданин | 2 — Foreign citizen -->
				<option value="3">{t('Mch_FnsMch_22')}</option> <!-- 3 — Лицо без гражданства | 3 — Stateless person -->
			</select>
		</div>
	</section>

	<section class="w-40">	
		<div class="w-v50">
			<label class="label-close" for="managerSnils">{t('Mch_FnsMch_23')}</label> <!-- СНИЛС лица действующего без доверенности (руководителя организации) | SNILS of the person acting without a power of attorney (head of the organization) -->
			<input
				id="managerSnils"
				type="text"
				bind:value={currentMchdStep.data.managerSnils.value}
				disabled={isMainPushed}
				placeholder="000-000-000 00"
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerSnils.isValid}
			/>
		</div>

		<div class="w-v50">
			<label class="label-close" for="managerInn">{t('Mch_FnsMch_24')}</label> <!-- ИНН физического лица действующего без доверенности (руководителя организации) | Individual TIN of the person acting without a power of attorney (head of the organization) -->
			<input
				id="managerInn"
				type="text"
				bind:value={currentMchdStep.data.managerInn.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_25') /* 12 цифр | 12 digits */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerInn.isValid}
			/>
		</div>
	</section>

	<div class="w-40">
		<button
			type="button"
			onclick={switchThirdStep}
			disabled={!secondDone}
			class="but-gr"
			id="mchd-tax-secondStep-button"
		>
			<span>
				{t('Mch_FnsMch_26')} <!-- Завершить 2 этап | Complete Stage 2 -->
			</span>
		</button>
	</div>
	
{/if}

{#if thirdStep}
	<section class="w-60 s-self-l">
		<h4 class="w-v100 t-fill x-self-c x-ce">
			{t('Mch_FnsMch_27')} <!-- Заполните данные доверителя | Fill in the principal's details -->
		</h4>
	</section>
	
	<section class="w-60">
		<div class="w-v33">
			<label class="label-close" for="userSurName">{t('Mch_FnsMch_28')}</label> <!-- Фамилия пользователя | User's last name -->
			<input
				id="userSurName"
				type="text"
				bind:value={currentMchdStep.data.userSurName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_29') /* Иванов | Ivanov */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userSurName.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="userFirstName">{t('Mch_FnsMch_30')}</label> <!-- Имя пользователя | User's first name -->
			<input
				id="userFirstName"
				type="text"
				bind:value={currentMchdStep.data.userFirstName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_31') /* Иван | Ivan */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userFirstName.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="userMidName">{t('Mch_FnsMch_32')}</label> <!-- Отчество пользователя | User's middle name -->
			<input
				id="userMidName"
				type="text"
				bind:value={currentMchdStep.data.userMidName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_33') /* Иванович | Ivanovich */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userMidName.isValid}
			/>
		</div>
	</section>

	<section class="w-40">
		<div class="w-v25">
			<label class="label-close" for="userBirthDay">{t('Mch_FnsMch_34')}</label> <!-- Дата рождения пользователя | User's date of birth -->
			<input
				id="userBirthDay"
				type="text"
				bind:value={currentMchdStep.data.userBirthDay.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_35') /* дд.мм.гггг | dd.mm.yyyy */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userBirthDay.isValid}
			/>
		</div>
		<div class="w-v35">
			<label class="label-close" for="userGender">{t('Mch_FnsMch_36')}</label> <!-- Пол пользователя | User's gender -->
			<select 
				id="userGender"
				bind:value={currentMchdStep.data.userGender.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userGender.isValid}
			>
				<option value="" disabled selected>{t('Mch_FnsMch_37')}</option> <!-- Выберите пол | Select gender -->
				<option value="1">{t('Mch_FnsMch_38')}</option> <!-- 1 — Мужской | 1 — Male -->
				<option value="2">{t('Mch_FnsMch_39')}</option> <!-- 2 — Женский | 2 — Female -->
			</select>
		</div>
		<div class="w-v40">
			<label class="label-close" for="userIsCitizen">{t('Mch_FnsMch_40')}</label> <!-- Гражданство | Citizenship -->
			<select
				id="userIsCitizen"
				bind:value={currentMchdStep.data.userIsCitizen.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userIsCitizen.isValid}
			>
				<option value="" disabled selected>{t('Mch_FnsMch_41')}</option> <!-- Выберите статус гражданства | Select citizenship status -->
				<option value="1">{t('Mch_FnsMch_42')}</option> <!-- 1 — Гражданин РФ | 1 — Russian Federation citizen -->
				<option value="2">{t('Mch_FnsMch_43')}</option> <!-- 2 — Иностранный гражданин | 2 — Foreign citizen -->
				<option value="3">{t('Mch_FnsMch_44')}</option> <!-- 3 — Лицо без гражданства | 3 — Stateless person -->
			</select>
		</div>

	</section>

	<section class="w-40">
		<div class="w-v50">
			<label class="label-close" for="userSnils">{t('Mch_FnsMch_45')}</label> <!-- СНИЛС пользователя | User's SNILS -->
			<input
				id="userSnils"
				type="text"
				bind:value={currentMchdStep.data.userSnils.value}
				disabled={isMainPushed}
				placeholder="000-000-000 00"
				class="input-gr"
				class:input-error={!currentMchdStep.data.userSnils.isValid}
			/>
		</div>

		<div class="w-v50">
			<label class="label-close" for="userInn">{t('Mch_FnsMch_46')}</label> <!-- ИНН пользователя | User's TIN -->
			<input
				id="userInn"
				type="text"
				bind:value={currentMchdStep.data.userInn.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_47') /* 12 цифр | 12 digits */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userInn.isValid}
			/>
		</div>
	</section>
		
	<section class="w-40" hidden={thirdStep}>
		<div class="w-v33">
			<label class="label-close" for="userPassportNumber">{t('Mch_FnsMch_48')}</label> <!-- Серия и номер паспорта | Passport series and number -->
			<input
				id="userPassportNumber"
				type="text"
				bind:value={currentMchdStep.data.userPassportNumber.value}
				disabled={isMainPushed}
				placeholder="00 00 000000"
				class="input-gr"
				class:input-error={!currentMchdStep.data.userPassportNumber.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="userPassportIssueDate">{t('Mch_FnsMch_49')}</label> <!-- Дата выдачи пасспорта | Passport issue date -->
			<input
				id="userPassportIssueDate"
				type="text"
				bind:value={currentMchdStep.data.userPassportIssueDate.value}
				disabled={isMainPushed}
				placeholder="00.00.0000"
				class="input-gr"
				class:input-error={!currentMchdStep.data.userPassportIssueDate.isValid}
			/>
		</div>
		<div>
			<label class="label-close" for="userPassportUssuerCode">{t('Mch_FnsMch_50')}</label> <!-- Код подразделения | Department code -->
			<input
				id="userPassportUssuerCode"
				type="text"
				bind:value={currentMchdStep.data.userPassportUssuerCode.value}
				disabled={isMainPushed}
				placeholder="000-000"
				class="input-gr"
				class:input-error={!currentMchdStep.data.userPassportUssuerCode.isValid}
			/>
		</div>

		
	</section>

	<section class="w-60">
		<div class="w-v100">
			<label class="label-close" for="userPassportIssueer">{t('Mch_FnsMch_51')}</label> <!-- Кем выдан пасорт  пользователя | Passport issuing authority -->
			<input
				id="userPassportIssueer"
				type="text"
				bind:value={currentMchdStep.data.userPassportIssueer.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_52') /* Наименование органа | Authority name */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userPassportIssueer.isValid}
			/>
		</div>
	</section>

	<div class="w-40">
		<button
			type="button"
			onclick={ switchForthStep }
			disabled={!thirdDone}
			class="but-gr"
		>
			<span>
				{t('Mch_FnsMch_53')} <!-- Завершить 3 этап | Complete Stage 3 -->
			</span>
		</button>
	</div>
	
{/if}


{#if forthStep}
	<section class="w-100">
		<h4 class="w-v100 t-fill x-self-c x-ce">
			{t('Mch_FnsMch_54')} <!-- Выберите полномочия | Select authorities -->
		</h4>
	</section>

	<div class="w-100">
		<input
			class="w-g5 x-self-c y-self-c"
			type="checkbox"
			checked={allPowersSelected}
			onchange={() => selectAllPowers()}
		/>

		<div class="w-g95">
			<button
				class="but-bl"
				type="button"
				onclick={() => selectAllPowers()}
				style={allPowersSelected 
					? "background-color: #1d4ed8 !important; border-color: #1e40af !important; color: #ffffff !important;" 
					: ""
				}
			>
				<span class="t-fill x-self-l x-st">
					{t('Mch_FnsMch_55')} <!-- Выбрать все машинописные полномочия для взаимодействия с ФНС РФ | Select all machine-readable authorities for interaction with the Federal Tax Service of Russia -->
				</span>
			</button>
		</div>
	</div>

	{#each allPowers as power (power)}
		<section class="w-100">
			<input
				class="w-g5 x-self-c y-self-c"
				type="checkbox"
				checked={selectedPowers.has(power)}
				onchange={() => togglePower(power)}
			>
			<div class="w-g95">
				<button
					class="but-gr"
					type="button"
					onclick={() => togglePower(power)}
					style={selectedPowers.has(power) 
						? "background-color: #15803d !important; border-color: #166534 !important; color: #ffffff !important;" 
						: ""
					}
						
				>
					<span class="t-fill w-g100 x-st">
						{#await currentMchdStep.get_power_info(power)}
							{t('Mch_FnsMch_56')} <!-- Загрузка | Loading -->
						{:then info} 
							{#if pageManager.lang === 'Ru'} 
								{info?.code} - {info?.name}
							{:else}
								{info?.code} - {info?.name_en}
							{/if}
						{:catch error}
							{t('Mch_FnsMch_57')} {error} <!-- ошибка - | error - -->
						{/await}
					</span>	
				</button>
			</div>
		</section>
	{/each}
{/if}


<section class="w-40 x-self-l">
    <div class="w-v50">
        <button
            class="but-pu"
            type="button"
            hidden={firstStep}
            onclick={switchFirstStep}
        >
            <span>
                {t('Mch_FnsMch_58')} <!-- Этап 1 | Stage 1 -->
            </span>
        </button>
    </div>

    <div class="w-v50">
        <button
            class="but-pu"
            type="button"
            hidden={secondStep}
            onclick={switchSecondStep}
        >
            <span>
                {t('Mch_FnsMch_59')} <!-- Этап 2 | Stage 2 -->
            </span>
        </button>
    </div>
</section>

<section class="w-40 x-self-l">
    <div class="w-v50">
        <button
            class="but-pu"
            type="button"
            hidden={thirdStep}
            onclick={switchThirdStep}
        >
            <span>
                {t('Mch_FnsMch_60')} <!-- Этап 3 | Stage 3 -->
            </span>
        </button>
    </div>

    <div class="w-v50">
        <button
            class="but-pu"
            type="button"
            hidden={forthStep}

            onclick={switchForthStep}
        >
            <span>
                {t('Mch_FnsMch_61')} <!-- Этап 4 | Stage 4 -->
            </span>
        </button>
    </div>
</section>


<section class="w-40">
	<div class="w-v50">
		<button
			type="button"
			id="MchdBtbMchdBtbLendBut"
			class="but-bl"
			onclick={lendMchd}
			disabled={!allDone || isMainPushed}
		>
			{#if isMainPushed}
				<span class="loading-content">
					<span class="loading-spinner"></span>
					{t('Mch_FnsMch_62')} <!-- Регистрация доверенности | Power of attorney registration -->
				</span>
			{:else}
				<span class=main-batton-span>
					{t('Mch_FnsMch_63')} <!-- Зарегистрировать доверенность | Register power of attorney -->
				</span>
			{/if}		
		</button>
	</div>
	<div class="w-v50">
        <button
            class="but-pu"
            type="button"
            onclick={()=>currentMchdStep.loadUser1()}
        >
            <span class="text-cut">
                {t('Mch_FnsMch_64')} <!-- Автозаполнение | Autofill -->
            </span>
        </button>
    </div>
</section>