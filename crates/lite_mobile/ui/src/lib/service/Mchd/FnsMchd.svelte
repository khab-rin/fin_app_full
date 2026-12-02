<script lang="ts">
    import { invoke } from "@tauri-apps/api/core";
    import { onMount } from "svelte";
    import { SvelteSet } from 'svelte/reactivity';
    import { currentMchdStep } from "$lib/models/Mchd/mchdManager.svelte"
	import {t} from "$lib/models/Lang";
    import type { HomeMchdPower } from "$lib/models/rustModels/HomeMchdPower";
    import type {MchdStep} from "$lib/models/rustModels/MchdStep";
    import type {MchdType} from "$lib/models/rustModels/MchdType";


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
	<section class="w-100">
		<div class="w-v33">
			<label class="label-close" for="PoaNumber">{t('Mch_FnsMch_0')}</label>
			<input
				id="PoaNumber"
				type="text"
				bind:value={currentMchdStep.data.PoaNumber.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_1')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.PoaNumber.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="PoaEndDate">{t('Mch_FnsMch_2')}</label>
			<input
				id="PoaEndDate"
				type="text"
				bind:value={currentMchdStep.data.PoaEndDate.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_3')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.PoaEndDate.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="taxOrgIdent">
				{t('Mch_FnsMch_4')}
				<span class="input-tool" data-input-tool="если вы уверены что не меняли место регистрации организации и в вашей налоговой не происходило слияний\разделений с момента регистрации вашей организации (ип), то это первые 4 цифры инн. В противном случае посмотрите этот код в сданной отчетности">?</span>
			</label>
			<input
				id="taxOrgIdent"
				type="text"
				bind:value={currentMchdStep.data.taxOrgIdent.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_5')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.taxOrgIdent.isValid}
			/>
		</div>
	</section>

	<div class="w-100">
		<button
			type="button"
			onclick={switchSecondStep}
			disabled={!firstDone}
			class="but-gr"
			id="mchd-tax-firstStep-button"
			
		>
			<span>
				{t('Mch_FnsMch_6')}
			</span>

		</button>
	</div>

{/if}


{#if secondStep}
	<div class="w-100">
		<p class="x-self-c x-cont-c with-info">
			{t('Mch_FnsMch_7')}
		</p>
	</div>

	<div class="w-100">
		<div class="w-v60">
			<label class="label-close" for="MchdBtbmanagerTitle">{t('Mch_FnsMch_8')}</label>
			<input
				id="MchdBtbmanagerTitle"
				type="text"
				bind:value={currentMchdStep.data.managerTitle.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_9')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerTitle.isValid}
			/>
		</div>
		<div class="w-v40">
			<label class="label-close t-fill" for="MchdBtbuserIsCitizen">{t('Mch_FnsMch_10')}</label>
			<select
				id="MchdBtbuserIsCitizen"
				bind:value={currentMchdStep.data.managerIsCitizen.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerIsCitizen.isValid}
			>
				<option value="" disabled selected>{t('Mch_FnsMch_11')}</option>
				<option value="1">{t('Mch_FnsMch_12')}</option>
				<option value="2">{t('Mch_FnsMch_13')}</option>
				<option value="3">{t('Mch_FnsMch_14')}</option>
			</select>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v33">
			<label class="label-close" for="MchdBtbmamagerSurName">{t('Mch_FnsMch_15')}</label>
			<input
				id="MchdBtbmamagerSurName"
				type="text"
				bind:value={currentMchdStep.data.managerSurName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_16')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerSurName.isValid}
			/>
		</div>
		<div  class="w-v33">
			<label class="label-close" for="MchdBtbmamagerFirstName">{t('Mch_FnsMch_17')}</label>
			<input
				id="MchdBtbmamagerFirstName"
				type="text"
				bind:value={currentMchdStep.data.managerFirstName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_18')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerFirstName.isValid}
			/>
		</div>

		<div  class="w-v33">
			<label 
				class="label-close" for="MchdBtbmanagerMidName"
			>{t('Mch_FnsMch_19')}</label>
			<input
				id="MchdBtbmanagerMidName"
				type="text"
				bind:value={currentMchdStep.data.managerMidName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_20')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerMidName.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div  class="w-v30">
			<label class="label-close" for="MchdBtbmanagerBirthDay">{t('Mch_FnsMch_21')}</label>
			<input
				id="MchdBtbmanagerBirthDay"
				type="text"
				bind:value={currentMchdStep.data.managerBirthDay.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_22')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerBirthDay.isValid}
			/>
		</div>

		<div  class="w-v40">
			<label class="label-close" for="MchdBtbmanagerSnils">{t('Mch_FnsMch_23')}</label>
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

		<div  class="w-v40">
			<label class="label-close" for="MchdBtbmanagerInn">{t('Mch_FnsMch_24')}</label>
			<input
				id="MchdBtbmanagerInn"
				type="text"
				bind:value={currentMchdStep.data.managerInn.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_25')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.managerInn.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v100">
			<button
				type="button"
				onclick={switchThirdStep}
				disabled={!secondDone}
				class="but-gr"
				id="MchdBtbmchd-tax-secondStep-button"
			>
				<span class="text-fill">
					{t('Mch_FnsMch_26')}
				</span>
			</button>
		</div>
	</div>
{/if}


{#if thirdStep}
	<div class="w-100">
		<p class="x-self-c x-cont-c with-info">
			{t('Mch_FnsMch_27')}
		</p>
	</div>

	<div class="w-100">
		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserSurName">{t('Mch_FnsMch_28')}</label>
			<input
				id="MchdBtbuserSurName"
				type="text"
				bind:value={currentMchdStep.data.userSurName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_29')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userSurName.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserFirstName">{t('Mch_FnsMch_30')}</label>
			<input
				id="MchdBtbuserFirstName"
				type="text"
				bind:value={currentMchdStep.data.userFirstName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_31')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userFirstName.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserMidName">{t('Mch_FnsMch_32')}</label>
			<input
				id="MchdBtbuserMidName"
				type="text"
				bind:value={currentMchdStep.data.userMidName.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_33')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userMidName.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserBirthDay">{t('Mch_FnsMch_34')}</label>
			<input
				id="MchdBtbuserBirthDay"
				type="text"
				bind:value={currentMchdStep.data.userBirthDay.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_35')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userBirthDay.isValid}
			/>
		</div>

		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserGender">{t('Mch_FnsMch_36')}</label>
			<select 
				id="MchdBtbuserGender"
				bind:value={currentMchdStep.data.userGender.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userGender.isValid}
			>
				<option value="" disabled selected>{t('Mch_FnsMch_37')}</option>
				<option value="1">{t('Mch_FnsMch_38')}</option>
				<option value="2">{t('Mch_FnsMch_39')}</option>
			</select>
		</div>

		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserIsCitizen">{t('Mch_FnsMch_40')}</label>
			<select
				id="MchdBtbuserIsCitizen"
				bind:value={currentMchdStep.data.userIsCitizen.value}
				disabled={isMainPushed}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userIsCitizen.isValid}
			>
				<option value="" disabled selected>{t('Mch_FnsMch_41')}</option>
				<option value="1">{t('Mch_FnsMch_42')}</option>
				<option value="2">{t('Mch_FnsMch_43')}</option>
				<option value="3">{t('Mch_FnsMch_44')}</option>
			</select>
		</div>
	</div>

	<div class=w-100>
		<div class="w-v50">
			<label class="label-close" for="MchdBtbuserSnils">{t('Mch_FnsMch_45')}</label>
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
			<label class="label-close" for="MchdBtbuserInn">{t('Mch_FnsMch_46')}</label>
			<input
				id="MchdBtbuserInn"
				type="text"
				bind:value={currentMchdStep.data.userInn.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_47')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userInn.isValid}
			/>
		</div>
	</div>

	<div class="w-100">
		<div class="w-v33">
			<label class="label-close" for="MchdBtbuserPassportNumber">{t('Mch_FnsMch_48')}</label>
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
			<label class="label-close" for="MchdBtbuserPassportNumber">{t('Mch_FnsMch_49')}</label>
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
			<label class="label-close" for="MchdBtbuserPassportUssuerCode">{t('Mch_FnsMch_50')}</label>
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
	</div>

	<div class="w-100">
		<div class="w-v100">
			<label class="label-close" for="MchdBtbuserPassportIssueer">{t('Mch_FnsMch_51')} </label>
			<input
				id="MchdBtbuserPassportIssueer"
				type="text"
				bind:value={currentMchdStep.data.userPassportIssueer.value}
				disabled={isMainPushed}
				placeholder={t('Mch_FnsMch_52')}
				class="input-gr"
				class:input-error={!currentMchdStep.data.userPassportIssueer.isValid}
			/>
		</div>

	</div>

	<div class="w-100">
		<div class="w-v100">
			<button
				type="button"
				onclick={switchForthStep}
				disabled={!thirdDone}
				class="but-gr"
			>
				<span class="text-fill">
					{t('Mch_FnsMch_53')}
				</span>
			</button>
		</div>
	</div>
{/if}



{#if forthStep}
	<div class="w-100">
		<p class="x-self-c x-cont-c with-info">
			{t('Mch_FnsMch_54')}
		</p>
	</div>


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
					{t('Mch_FnsMch_55')}
				</span>
			</button>
		</div>
	</div>

	{#each allPowers as power (power)}
		<div class="w-100">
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
							{t('Mch_FnsMch_56')}
						{:then info} 
							{info?.code} - {info?.name}
						{:catch error}
							{t('Mch_FnsMch_57')} {error}
						{/await}
					</span>	
				</button>
			</div>
		</div>
	{/each}
{/if}



<div class="w-100">
    <div class="w-v50">
        <button
            class="but-pu"
            type="button"
            hidden={firstStep}
            onclick={switchFirstStep}
        >
            <span class="text-cut">
                {t('Mch_FnsMch_58')}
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
                {t('Mch_FnsMch_59')}
            </span>
        </button>
    </div>
</div>

<div class="w-100">
    <div class="w-v50">
        <button
            class="but-pu"
            type="button"
            hidden={thirdStep}
            onclick={switchThirdStep}
        >
            <span class="text-cut">
                {t('Mch_FnsMch_60')}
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
                {t('Mch_FnsMch_61')}
            </span>
        </button>
    </div>
</div>


<div class="w-100">
	<div class="w-v50">
        <button
            class="but-gr"
            type="button"
            onclick={()=>currentMchdStep.loadUser1()}
        >
            <span class="text-cut">
                {t('Mch_FnsMch_62')}
            </span>
        </button>
    </div>

	<div class="w-v50">
		<button
			type="button"
			id="MchdBtbMchdBtbLendBut"
			class="but-gr"
			onclick={lendMchd}
			disabled={isMainPushed || !allDone}>
				{#if isMainPushed}
					<span class="loading-content">
						<span class="loading-spinner"></span>
						{t('Mch_FnsMch_63')}
					</span>
				{:else}
					<span class=main-batton-span>
						{t('Mch_FnsMch_64')}
					</span>
				{/if}
		</button>
	</div>
</div>