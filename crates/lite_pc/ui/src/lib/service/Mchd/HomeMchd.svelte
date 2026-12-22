<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { onMount } from "svelte";
    import { SvelteSet } from 'svelte/reactivity';
    import { currentMchdStep } from "$lib/models/Mchd/mchdManager.svelte"

    import type { HomeMchdPower } from "$lib/models/rustModels/HomeMchdPower";
    import type {MchdStep} from "$lib/models/rustModels/MchdStep";
    import type {MchdType} from "$lib/models/rustModels/MchdType";
	import { pageManager } from "$lib/models/MainManager/MainManager.svelte";
	import {t} from '$lib/models/Lang';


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
            allPowers = await invoke<HomeMchdPower[]>("cmd_get_all_home_powers");
        } catch(err) {
            console.error("Ошибка при получении полномочий:", err);
            const nextStep: MchdStep = {TryLater: {text: "ClientServiceError"}};
            currentMchdStep.step = nextStep;;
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
            mchdType: "HomeMchd" satisfies MchdType,
            powers: Array.from(selectedPowers)
        }

		if (data.taxOrgIdent.length != 4) {
			data.taxOrgIdent = "0000"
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
		<div class="w-v50">
			<label class="label-close" for="PoaNumber">{t('Mch_HomMch_0')}</label> <!-- Внутренний номер доверенности организации | Internal power of attorney number of the organization -->
			<input
				id="PoaNumber"
				type="text"
				bind:value={currentMchdStep.data.PoaNumber.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_1') /* строка до 50 знаков | string up to 50 characters */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.PoaNumber.isValid}
			/>
		</div>

		<div class="w-v50">
			<label class="label-close" for="PoaEndDate">{t('Mch_HomMch_2')}</label> <!-- Дата до которой действует доверенность | Power of attorney expiration date -->
			<input
				id="PoaEndDate"
				type="text"
				bind:value={currentMchdStep.data.PoaEndDate.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_3') /* Введите дату в формаде дд.мм.гггг | Enter date in dd.mm.yyyy format */}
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
			id="mchd-tax-firstStep-button"
			
		>
			<span>
				{t('Mch_HomMch_4')} <!-- Завершить 1 этап | Complete Stage 1 -->
			</span>
		</button>
	</div>
	
{/if}

{#if secondStep}
	<section class="w-66 x-self-l">
		<h5 class="w-v100 x-self-c x-ce t-fill">
			{t('Mch_HomMch_5')} <!-- Заполните данные лица с правом действия без доверенности | Fill in the details of the person authorized to act without a power of attorney -->
		</h5>
	</section>

	<section class="w-60">
		<div class="v-v33">
			<label class="label-close" for="mamagerSurName">{t('Mch_HomMch_6')}</label> <!-- Фамилия лица действующего без доверенности (руководителя организации) | Last name of the person acting without a power of attorney (head of the organization) -->
			<input
				id="mamagerSurName"
				type="text"
				bind:value={currentMchdStep.data.managerSurName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_7') /* Иванов | Ivanov */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerSurName.isValid}
			/>
		</div>

		<div class="v-v33">
			<label class="label-close" for="mamagerFirstName">{t('Mch_HomMch_8')}</label> <!-- Имя лица действующего без доверенности (руководителя организации) | First name of the person acting without a power of attorney (head of the organization) -->
			<input
				id="mamagerFirstName"
				type="text"
				bind:value={currentMchdStep.data.managerFirstName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_9') /* Иван | Ivan */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerFirstName.isValid}
			/>
		</div>

		<div class="v-v33">
			<label class="label-close" for="managerMidName">{t('Mch_HomMch_10')}</label> <!-- Отчество  лица действующего без доверенности (руководителя организации) | Middle name of the person acting without a power of attorney (head of the organization) -->
			<input
				id="managerMidName"
				type="text"
				bind:value={currentMchdStep.data.managerMidName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_11') /* Иванович | Ivanovich */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerMidName.isValid}
			/>
		</div>
	</section>

	<section class="w-60">
		<div class="w-v33">
			<label class="label-close" for="managerBirthDay">{t('Mch_HomMch_12')}</label> <!-- Дата рождения лица действующего без доверенности (руководителя организации) | Date of birth of the person acting without a power of attorney (head of the organization) -->
			<input
				id="managerBirthDay"
				type="text"
				bind:value={currentMchdStep.data.managerBirthDay.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_13') /* дд.мм.гггг | dd.mm.yyyy */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerBirthDay.isValid}
			/>
		</div>
		<div class="w-v33">
			<label class="label-close" for="managerTitle">{t('Mch_HomMch_14')}</label> <!-- Должность лица действующего без доверенности (руководителя организации) | Position of the person acting without a power of attorney (head of the organization) -->
			<input
				id="managerTitle"
				type="text"
				bind:value={currentMchdStep.data.managerTitle.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_15') /* Например: Директор | For example: Director */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerTitle.isValid}
			/>
		</div>
		<div class="w-v33">
			<label class="label-close" for="userIsCitizen">{t('Mch_HomMch_16')}</label> <!-- Гражданство | Citizenship -->
			<select
				id="userIsCitizen"
				bind:value={currentMchdStep.data.managerIsCitizen.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerIsCitizen.value}
			>
				<option value="" disabled selected>{t('Mch_HomMch_17')}</option> <!-- Выберите статус гражданства | Select citizenship status -->
				<option value="1">{t('Mch_HomMch_18')}</option> <!-- 1 — Гражданин РФ | 1 — Russian Federation citizen -->
				<option value="2">{t('Mch_HomMch_19')}</option> <!-- 2 — Иностранный гражданин | 2 — Foreign citizen -->
				<option value="3">{t('Mch_HomMch_20')}</option> <!-- 3 — Лицо без гражданства | 3 — Stateless person -->
			</select>
		</div>
	</section>

	<section class="w-40">
		<div class="w-v50">
			<label class="label-close" for="managerSnils">{t('Mch_HomMch_21')}</label> <!-- СНИЛС лица действующего без доверенности (руководителя организации) | SNILS of the person acting without a power of attorney (head of the organization) -->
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
			<label class="label-close" for="managerInn">{t('Mch_HomMch_22')}</label> <!-- ИНН физического лица действующего без доверенности (руководителя организации) | Individual TIN of the person acting without a power of attorney (head of the organization) -->
			<input
				id="managerInn"
				type="text"
				bind:value={currentMchdStep.data.managerInn.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_23') /* 12 цифр | 12 digits */}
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
			id="mchd-tax-secondStep-button"
		>
			<span>
				{t('Mch_HomMch_24')} <!-- Завершить 2 этап | Complete Stage 2 -->
			</span>
		</button>
	</section>
	
{/if}

{#if thirdStep}
	<section class="w-60 s-self-l">
		<h4 class="w-v100 t-fill x-self-c x-ce">
			{t('Mch_HomMch_25')} <!-- Заполните данные доверителя | Fill in the principal's details -->
		</h4>
	</section>

	<section class="w-60">
		<div class="w-v33">
			<label class="label-close" for="userSurName">{t('Mch_HomMch_26')}</label> <!-- Фамилия пользователя | User's last name -->
			<input
				id="userSurName"
				type="text"
				bind:value={currentMchdStep.data.userSurName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_27') /* Иванов | Ivanov */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userSurName.isValid}
			/>
		</div>
		<div class="w-v33">
			<label class="label-close" for="userFirstName">{t('Mch_HomMch_28')}</label> <!-- Имя пользователя | User's first name -->
			<input
				id="userFirstName"
				type="text"
				bind:value={currentMchdStep.data.userFirstName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_29') /* Иван | Ivan */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userFirstName.isValid}
			/>
		</div>
		<div class="w-v33">
			<label class="label-close" for="userMidName">{t('Mch_HomMch_30')}</label> <!-- Отчество пользователя | User's middle name -->
			<input
				id="userMidName"
				type="text"
				bind:value={currentMchdStep.data.userMidName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_31') /* Иванович | Ivanovich */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userMidName.isValid}
			/>
		</div>
	</section>

	<section class="w-40">
		<div class="w-v33">
			<label class="label-close" for="userBirthDay">{t('Mch_HomMch_32')}</label> <!-- Дата рождения пользователя | User's date of birth -->
			<input
				id="userBirthDay"
				type="text"
				bind:value={currentMchdStep.data.userBirthDay.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_33') /* дд.мм.гггг | dd.mm.yyyy */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userBirthDay.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="userGender">{t('Mch_HomMch_34')}</label> <!-- Пол пользователя | User's gender -->
			<select 
				id="userGender"
				bind:value={currentMchdStep.data.userGender.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userGender.isValid}
			>
				<option value="" disabled selected>{t('Mch_HomMch_35')}</option> <!-- Выберите пол | Select gender -->
				<option value="1">{t('Mch_HomMch_36')}</option> <!-- 1 — Мужской | 1 — Male -->
				<option value="2">{t('Mch_HomMch_37')}</option> <!-- 2 — Женский | 2 — Female -->
			</select>
		</div>

		<div class="w-v33">
			<label class="label-close" for="userIsCitizen">{t('Mch_HomMch_38')}</label> <!-- Гражданство | Citizenship -->
			<select
				id="userIsCitizen"
				bind:value={currentMchdStep.data.userIsCitizen.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userIsCitizen.value}
			>
				<option value="" disabled selected>{t('Mch_HomMch_39')}</option> <!-- Выберите статус гражданства | Select citizenship status -->
				<option value="1">{t('Mch_HomMch_40')}</option> <!-- 1 — Гражданин РФ | 1 — Russian Federation citizen -->
				<option value="2">{t('Mch_HomMch_41')}</option> <!-- 2 — Иностранный гражданин | 2 — Foreign citizen -->
				<option value="3">{t('Mch_HomMch_42')}</option> <!-- 3 — Лицо без гражданства | 3 — Stateless person -->
			</select>
		</div>
	</section>


	<section class="w-40">
		<div class="w-v50">
			<label class="label-close" for="userSnils">{t('Mch_HomMch_43')}</label> <!-- СНИЛС пользователя | User's SNILS -->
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
			<label class="label-close" for="userInn">{t('Mch_HomMch_44')}</label> <!-- ИНН пользователя | User's TIN -->
			<input
				id="userInn"
				type="text"
				bind:value={currentMchdStep.data.userInn.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_45') /* 12 цифр | 12 digits */}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userInn.isValid}
			/>
		</div>
	</section>

	<section class="w-40">
		<div class="w-v33">
			<label class="label-close" for="userPassportNumber">{t('Mch_HomMch_46')}</label> <!-- Серия и номер паспорта | Passport series and number -->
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
			<label class="label-close" for="userPassportNumber">{t('Mch_HomMch_47')}</label> <!-- Дата выдачи пасспорта | Passport issue date -->
			<input
				id="userPassportNumber"
				type="text"
				bind:value={currentMchdStep.data.userPassportIssueDate.value}
				disabled={isMainPushed}
				placeholder="00.00.0000"
				class="input-gr"
				class:input-error={!currentMchdStep.data.userPassportIssueDate.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="userPassportUssuerCode">{t('Mch_HomMch_48')}</label> <!-- Код подразделения | Department code -->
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
			<label class="label-close" for="userPassportIssueer">{t('Mch_HomMch_49')}</label> <!-- Кем выдан пасорт  пользователя | Passport issuing authority -->
			<input
				id="userPassportIssueer"
				type="text"
				bind:value={currentMchdStep.data.userPassportIssueer.value}
				disabled={isMainPushed}
				placeholder={t('Mch_HomMch_50') /* Наименование органа | Authority name */}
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
			<span>
				{t('Mch_HomMch_51')} <!-- Завершить 3 этап | Complete Stage 3 -->
			</span>
		</button>
	</section>
{/if}

{#if forthStep}
	<section class="w-100">
		<h4 class="w-v100 t-fill x-self-c x-ce">
			{t('Mch_HomMch_52')} <!-- Выберите полномочия | Select authorities -->
		</h4>
	</section>

	<section class="w-100">
		<input
			type="checkbox"
			class="w-g5 x-self-c y-self-c"
			checked={allPowersSelected}
			onchange={() => selectAllPowers()}
		/>
		<button
			type="button"
			class="but-bl"
			onclick={() => selectAllPowers()}
			style={allPowersSelected 
				? "background-color: #15803d !important; border-color: #166534 !important; color: #ffffff !important;" 
				: ""
			}
		>
			<span class="t-fill w-g100 x-st">
				{t('Mch_HomMch_53')} <!-- Выбрать все полномочия для операций в системе | Select all authorities for system operations -->
			</span>
		</button>
		
	</section>

	{#each allPowers as power (power)}

		<section class="w-100 y-ce">
			<input 
				type="checkbox"
				class="w-v5"
				checked={selectedPowers.has(power)}
				onchange={()=>togglePower(power)}
			>
			<button
				type="button"
				class="but-gr"
				onclick={()=>togglePower(power)}
				style={selectedPowers.has(power) 
					? "background-color: #15803d !important; border-color: #166534 !important; color: #ffffff !important;" 
					: ""
				}
			>
				<span class="t-fill w-g100 x-st">
					{#await currentMchdStep.get_power_info(power)}
						{t('Mch_HomMch_54')} <!-- Загрузка | Loading -->
					{:then info} 
						{#if pageManager.lang === 'Ru'} 
							{info?.code} - {info?.name}
						{:else}
							{info?.code} - {info?.name_en}
						{/if}
					{:catch error}
						{t('Mch_HomMch_55')} {error} <!-- ошибка - | error - -->
					{/await}
				</span>

			</button>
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
            <span class="but-pu-span">
                {t('Mch_HomMch_56')} <!-- Этап 1 | Stage 1 -->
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
            <span class="but-pu-span">
                {t('Mch_HomMch_57')} <!-- Этап 2 | Stage 2 -->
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
            <span class="but-pu-span">
                {t('Mch_HomMch_58')} <!-- Этап 3 | Stage 3 -->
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
            <span class="but-pu-span">
                {t('Mch_HomMch_59')} <!-- Этап 4 | Stage 4 -->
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
			disabled={!allDone || isMainPushed}>
			{#if isMainPushed}
				<span class="loading-content">
					<span class="loading-spinner"></span>
					{t('Mch_HomMch_60')} <!-- Регистрация доверенности | Power of attorney registration -->
				</span>
			{:else}
				<span class=main-batton-span>
					{t('Mch_HomMch_61')} <!-- Зарегистрировать доверенность | Register power of attorney -->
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
                {t('Mch_HomMch_62')} <!-- Автозаполнение | Autofill -->
            </span>
        </button>
    </div>
</section>