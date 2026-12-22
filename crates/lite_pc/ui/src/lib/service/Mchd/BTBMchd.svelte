<script lang="ts">
	import {t} from "$lib/models/Lang";
    import { invoke } from "@tauri-apps/api/core";
    import { onMount } from "svelte";
    import { SvelteSet } from 'svelte/reactivity';
    import { currentMchdStep } from "$lib/models/Mchd/mchdManager.svelte"

    import type { HomeMchdPower } from "$lib/models/rustModels/HomeMchdPower";
    import type {MchdStep} from "$lib/models/rustModels/MchdStep";
    import type {MchdType} from "$lib/models/rustModels/MchdType";
	import { pageManager } from "$lib/models/MainManager/MainManager.svelte";



    let selectedPowers = new SvelteSet<HomeMchdPower>();
    let allPowers = $state<HomeMchdPower[]>([]);

    let firstDone = $derived(
        currentMchdStep.data.PoaNumber.isValid && 
        currentMchdStep.data.PoaEndDate.isValid);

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
            allPowers = await invoke<HomeMchdPower[]>("cmd_get_all_btb_powers");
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
        if (isMainPushed || !allDone) {return;}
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
            mchdType: "BTBMchd" satisfies MchdType,
            powers: Array.from(selectedPowers)
        }
		if (data.taxOrgIdent.length != 4) {
			data.taxOrgIdent = "0000"
		}

        try {
            const nextStep = await invoke<MchdStep>("cmd_make_xml_doc_files", {data: data})
			isMainPushed = false;
            currentMchdStep.step = nextStep;
        } catch(err) {
            console.error("cmd_make_xml_doc_files FAILED, err = ", err);
            const nextStep: MchdStep = {TryLater: {text: "ClientServiceError"}};
			isMainPushed = false;
            currentMchdStep.step = nextStep;
        }
    }

    onMount(() => {
        loadPowers();
    });
    
</script>

{#if firstStep}
	<section class="w-40">
		<div class="w-v50">
			<label class="label-close" for="MchdBtbPoaNumber">{t('Mch_BTBMch_0')}</label> <!-- Внутренний номер доверенности организации | Internal power of attorney number of the organization -->
			<input
				id="MchdBtbPoaNumber"
				type="text"
				bind:value={currentMchdStep.data.PoaNumber.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_1') /* строка до 50 знаков | string up to 50 characters */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.PoaNumber.isValid}
			/>
		</div>

		<div class="w-v50">
			<label class="label-close" for="MchdBtbPoaEndDate">{t('Mch_BTBMch_2')}</label> <!-- Дата до которой действует доверенность | Power of attorney expiration date -->
			<input
				id="MchdBtbPoaEndDate"
				type="text"
				bind:value={currentMchdStep.data.PoaEndDate.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_3') /* Введите дату в формаде дд.мм.гггг | Enter date in dd.mm.yyyy format */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.PoaEndDate.isValid}
			/>

		</div>
	</section>

	<div class="w-40">
		<button
			type="button"
			onclick={switchSecondStep}
			disabled={!firstDone}
			class="but-gr"
			id="MchdBtbmchd-tax-firstStep-button"
			
		>
			<span class="text-fill">
				{t('Mch_BTBMch_4')} <!-- Завершить 1 этап | Complete Stage 1 -->
			</span>

		</button>
	</div>
{/if}


{#if secondStep}
	<section class="w-66 x-self-l">
		<h5 class="w-v100 x-self-c x-ce t-fill">
			{t('Mch_BTBMch_5')} <!-- Заполните данные лица с правом действия без доверенности | Fill in the details of the person authorized to act without a power of attorney -->
		</h5>
	</section>

	<section class="w-40">
		<div class="w-v50">
			<label class="label-close t-fill" for="MchdBtbmanagerTitle">{t('Mch_BTBMch_6')}</label> <!-- Должность лица действующего без доверенности (руководителя организации) | Position of the person acting without a power of attorney (head of the organization) -->
			<input
				id="MchdBtbmanagerTitle"
				type="text"
				bind:value={currentMchdStep.data.managerTitle.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_7') /* Например: Директор | For example: Director */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerTitle.isValid}
			/>
		</div>
		<div class="w-v50">
			<label class="label-close t-fill" for="MchdBtbuserIsCitizen">{t('Mch_BTBMch_8')}</label> <!-- Гражданство | Citizenship -->
			<select
				id="MchdBtbuserIsCitizen"
				bind:value={currentMchdStep.data.managerIsCitizen.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerIsCitizen.isValid}
			>
				<option value="" disabled selected>{t('Mch_BTBMch_9')}</option> <!-- Выберите статус гражданства | Select citizenship status -->
				<option value="1">{t('Mch_BTBMch_10')}</option> <!-- 1 — Гражданин РФ | 1 — Russian Federation citizen -->
				<option value="2">{t('Mch_BTBMch_11')}</option> <!-- 2 — Иностранный гражданин | 2 — Foreign citizen -->
				<option value="3">{t('Mch_BTBMch_12')}</option> <!-- 3 — Лицо без гражданства | 3 — Stateless person -->
			</select>
		</div>
	</section>

	<section class="w-60">
		<div  class="w-v33">
			<label class="label-close" for="MchdBtbmamagerSurName">{t('Mch_BTBMch_13')}</label> <!-- Фамилия лица действующего без доверенности (руководителя организации) | Last name of the person acting without a power of attorney (head of the organization) -->
			<input
				id="MchdBtbmamagerSurName"
				type="text"
				bind:value={currentMchdStep.data.managerSurName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_14') /* Иванов | Ivanov */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerSurName.isValid}
			/>
		</div>

		<div  class="w-v33">
			<label class="label-close" for="MchdBtbmamagerFirstName">{t('Mch_BTBMch_15')}</label> <!-- Имя лица действующего без доверенности (руководителя организации) | First name of the person acting without a power of attorney (head of the organization) -->
			<input
				id="MchdBtbmamagerFirstName"
				type="text"
				bind:value={currentMchdStep.data.managerFirstName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_16') /* Иван | Ivan */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerFirstName.isValid}
			/>
		</div>

		<div  class="w-v33">
			<label 
				class="label-close" for="MchdBtbmanagerMidName"
			>{t('Mch_BTBMch_17')}</label> <!-- Отчество  лица действующего без доверенности (руководителя организации) | Middle name of the person acting without a power of attorney (head of the organization) -->
			<input
				id="MchdBtbmanagerMidName"
				type="text"
				bind:value={currentMchdStep.data.managerMidName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_18') /* Иванович | Ivanovich */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerMidName.isValid}
			/>
		</div>
	</section>

	<section class="w-60">
		<div>
			<label class="label-close" for="MchdBtbmanagerBirthDay">{t('Mch_BTBMch_19')}</label> <!-- Дата рождения лица действующего без доверенности (руководителя организации) | Date of birth of the person acting without a power of attorney (head of the organization) -->
			<input
				id="MchdBtbmanagerBirthDay"
				type="text"
				bind:value={currentMchdStep.data.managerBirthDay.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_20') /* дд.мм.гггг | dd.mm.yyyy */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerBirthDay.isValid}
			/>
		</div>

		<div>
			<label class="label-close" for="MchdBtbmanagerSnils">{t('Mch_BTBMch_21')}</label> <!-- СНИЛС лица действующего без доверенности (руководителя организации) | SNILS of the person acting without a power of attorney (head of the organization) -->
			<input
				id="MchdBtbmanagerSnils"
				type="text"
				bind:value={currentMchdStep.data.managerSnils.value}
				disabled={isMainPushed}
				placeholder="000-000-000 00"
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerSnils.isValid}
			/>
		</div>

		<div>
			<label class="label-close" for="MchdBtbmanagerInn">{t('Mch_BTBMch_22')}</label> <!-- ИНН физического лица действующего без доверенности (руководителя организации) | Individual TIN of the person acting without a power of attorney (head of the organization) -->
			<input
				id="MchdBtbmanagerInn"
				type="text"
				bind:value={currentMchdStep.data.managerInn.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_23') /* 12 цифр | 12 digits */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerInn.isValid}
			/>
		</div>
	</section>

	<section class="w-40">
		<button
			type="button"
			onclick={switchThirdStep}
			disabled={!secondDone}
			class="but-gr"
			id="MchdBtbmchd-tax-secondStep-button"
		>
			<span class="text-fill">
				{t('Mch_BTBMch_24')} <!-- Завершить 2 этап | Complete Stage 2 -->
			</span>
		</button>
	</section>
{/if}


{#if thirdStep}
	<section class="w-60 s-self-l">
		<h4 class="w-v100 t-fill x-self-c x-ce">
			{t('Mch_BTBMch_25')} <!-- Заполните данные доверителя | Fill in the principal's details -->
		</h4>
	</section>

	<section class="w-66">
		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserSurName">{t('Mch_BTBMch_26')}</label> <!-- Фамилия пользователя | User's last name -->
			<input
				id="MchdBtbuserSurName"
				type="text"
				bind:value={currentMchdStep.data.userSurName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_27') /* Иванов | Ivanov */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userSurName.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserFirstName">{t('Mch_BTBMch_28')}</label> <!-- Имя пользователя | User's first name -->
			<input
				id="MchdBtbuserFirstName"
				type="text"
				bind:value={currentMchdStep.data.userFirstName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_29') /* Иван | Ivan */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userFirstName.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserMidName">{t('Mch_BTBMch_30')}</label> <!-- Отчество пользователя | User's middle name -->
			<input
				id="MchdBtbuserMidName"
				type="text"
				bind:value={currentMchdStep.data.userMidName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_31') /* Иванович | Ivanovich */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userMidName.isValid}
			/>
		</div>
	</section>

	<section class="w-66">
		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserBirthDay">{t('Mch_BTBMch_32')}</label> <!-- Дата рождения пользователя | User's date of birth -->
			<input
				id="MchdBtbuserBirthDay"
				type="text"
				bind:value={currentMchdStep.data.userBirthDay.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_33') /* дд.мм.гггг | dd.mm.yyyy */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userBirthDay.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserGender">{t('Mch_BTBMch_34')}</label> <!-- Пол пользователя | User's gender -->
			<select 
				id="MchdBtbuserGender"
				bind:value={currentMchdStep.data.userGender.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userGender.isValid}
			>
				<option value="" disabled selected>{t('Mch_BTBMch_35')}</option> <!-- Выберите пол | Select gender -->
				<option value="1">{t('Mch_BTBMch_36')}</option> <!-- 1 — Мужской | 1 — Male -->
				<option value="2">{t('Mch_BTBMch_37')}</option> <!-- 2 — Женский | 2 — Female -->
			</select>
		</div>

		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserIsCitizen">{t('Mch_BTBMch_38')}</label> <!-- Гражданство | Citizenship -->
			<select
				id="MchdBtbuserIsCitizen"
				bind:value={currentMchdStep.data.userIsCitizen.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userIsCitizen.isValid}
			>
				<option value="" disabled selected>{t('Mch_BTBMch_39')}</option> <!-- Выберите статус гражданства | Select citizenship status -->
				<option value="1">{t('Mch_BTBMch_40')}</option> <!-- 1 — Гражданин РФ | 1 — Russian Federation citizen -->
				<option value="2">{t('Mch_BTBMch_41')}</option> <!-- 2 — Иностранный гражданин | 2 — Foreign citizen -->
				<option value="3">{t('Mch_BTBMch_42')}</option> <!-- 3 — Лицо без гражданства | 3 — Stateless person -->
			</select>
		</div>
	</section>

	<section class=w-40>
		<div class="w-v50">
			<label class="label-close" for="MchdBtbuserSnils">{t('Mch_BTBMch_43')}</label> <!-- СНИЛС пользователя | User's SNILS -->
			<input
				id="MchdBtbuserSnils"
				type="text"
				bind:value={currentMchdStep.data.userSnils.value}
				disabled={isMainPushed}
				placeholder="000-000-000 00"
				class="input-gr"
				class:input-error={!currentMchdStep.data.userSnils.isValid}
			/>
		</div>

		<div class="w-v50">
			<label class="label-close" for="MchdBtbuserInn">{t('Mch_BTBMch_44')}</label> <!-- ИНН пользователя | User's TIN -->
			<input
				id="MchdBtbuserInn"
				type="text"
				bind:value={currentMchdStep.data.userInn.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_45') /* 12 цифр | 12 digits */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userInn.isValid}
			/>
		</div>
	</section>

	<section class="w-60">
		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserPassportNumber">{t('Mch_BTBMch_46')}</label> <!-- Серия и номер паспорта | Passport series and number -->
			<input
				id="MchdBtbuserPassportNumber"
				type="text"
				bind:value={currentMchdStep.data.userPassportNumber.value}
				disabled={isMainPushed}
				placeholder="00 00 000000"
				class="input-gr"
				class:input-error={!currentMchdStep.data.userPassportNumber.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserPassportNumber">{t('Mch_BTBMch_47')}</label> <!-- Дата выдачи пасспорта | Passport issue date -->
			<input
				id="MchdBtbuserPassportNumber"
				type="text"
				bind:value={currentMchdStep.data.userPassportIssueDate.value}
				disabled={isMainPushed}
				placeholder="00.00.0000"
				class="input-gr"
				class:input-error={!currentMchdStep.data.userPassportIssueDate.isValid}
			/>
		</div>
		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserPassportUssuerCode">{t('Mch_BTBMch_48')}</label> <!-- Код подразделения | Department code -->
			<input
				id="MchdBtbuserPassportUssuerCode"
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
			<label class="label-close" for="MchdBtbuserPassportIssueer">{t('Mch_BTBMch_49')}</label> <!-- Кем выдан пасорт  пользователя | Passport issuing authority -->
			<input
				id="MchdBtbuserPassportIssueer"
				type="text"
				bind:value={currentMchdStep.data.userPassportIssueer.value}
				disabled={isMainPushed}
				placeholder={t('Mch_BTBMch_50') /* Наименование органа | Authority name */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userPassportIssueer.isValid}
			/>
		</div>

	</section>

	<section class="w-40">
		<button
			type="button"
			onclick={ switchForthStep }
			disabled={!thirdDone}
			class="but-gr"
		>
			<span class="text-fill">
				{t('Mch_BTBMch_51')} <!-- Завершить 3 этап | Complete Stage 3 -->
			</span>
		</button>
	</section>
{/if}



{#if forthStep}
	<section class="w-100">
		<h4 class="w-v100 t-fill x-self-c x-ce">
			{t('Mch_BTBMch_52')} <!-- Выберите полномочия | Select authorities -->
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
					{t('Mch_BTBMch_53')} <!-- Выбрать все машинописные полномочия для взаимодействия с контрагентами | Select all machine-readable authorities for interaction with counterparties -->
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
							{t('Mch_BTBMch_54')} <!-- Загрузка | Loading -->
						{:then info}
							{#if pageManager.lang === 'Ru'} 
								{info?.code} - {info?.name}
							{:else}
								{info?.code} - {info?.name_en}
							{/if}
						{:catch error}
							{t('Mch_BTBMch_55')} {error} <!-- ошибка - | error - -->
						{/await}
					</span>	
				</button>
			</div>
		</section>
	{/each}
{/if}



<section class="w-40">
    <div class="w-v50">
        <button
            class="but-pu"
            type="button"
            hidden={firstStep}
            onclick={switchFirstStep}
        >
            <span class="text-cut">
                {t('Mch_BTBMch_56')} <!-- Этап 1 | Stage 1 -->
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
            <span class="text-cut">
                {t('Mch_BTBMch_57')} <!-- Этап 2 | Stage 2 -->
            </span>
        </button>
    </div>
</section>

<section class="w-40">
    <div class="w-v50">
        <button
            class="but-pu"
            type="button"
            hidden={thirdStep}
            onclick={switchThirdStep}
        >
            <span class="text-cut">
                {t('Mch_BTBMch_58')} <!-- Этап 3 | Stage 3 -->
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
            <span class="text-cut">
                {t('Mch_BTBMch_59')} <!-- Этап 4 | Stage 4 -->
            </span>
        </button>
    </div>
</section>


<section class="w-40">
	<div class="w-v50">
        <button
            class="but-pu"
            type="button"
            onclick={()=>currentMchdStep.loadUser1()}
        >
            <span class="text-cut">
                {t('Mch_BTBMch_60')} <!-- Автозаполнение | Autofill -->
            </span>
        </button>
    </div>

	<div class="w-v50">
		<button
			type="button"
			id="MchdBtbMchdBtbLendBut"
			class="but-bl"
			onclick={lendMchd}
			disabled={isMainPushed || !allDone}>
				{#if isMainPushed}
					<span class="loading-content">
						<span class="loading-spinner"></span>
						{t('Mch_BTBMch_61')} <!-- Регистрация доверенности | Power of attorney registration -->
					</span>
				{:else}
					<span class=main-batton-span>
						{t('Mch_BTBMch_62')} <!-- Зарегистрировать доверенность | Register power of attorney -->
					</span>
				{/if}
		</button>
	</div>
</section>