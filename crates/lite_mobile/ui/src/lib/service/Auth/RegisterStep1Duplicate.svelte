<script lang='ts'>
    import {onMount} from 'svelte';
    import {currAuthStep} from '$lib/models/Auth/AuthStep.svelte';
    import {AuthStepType} from '$lib/models/Auth/AuthValues';
	import {t} from "$lib/models/Lang";

    let surName = "";
    let firstName = "";
    let midName = "";
    let persInn = "";
    let snils = "";
    let compInn = "";
    let kpp = "";
    let phone = "";
    let email = "";

    onMount(async() => {
        if (AuthStepType.RegisterStep1Duplicate in currAuthStep.step) {
            const data = currAuthStep.step.RegisterStep1Duplicate;
            surName = data.sur_name;
            firstName = data.first_name;
            midName = data.mid_name;
            persInn = data.pers_inn;
            snils = data.snils;
            compInn = data.comp_inn;
            kpp = data.kpp;
            phone = data.phone;
            email = data.email;
             
        } else {
            console.error("asdf");
        }
    });

</script>

<div class="info-section">
    <h3>{t("Aut_RegSte1Dup_0")}</h3>
    
    <dl class="info-list">
        <div class="info-row">
            <dt>{t('Aut_RegSte1Dup_1')}</dt>
            <dd>{surName || "—"}</dd>
        </div>

        <div class="info-row">
            <dt>{t('Aut_RegSte1Dup_2')}</dt>
            <dd>{firstName || "—"}</dd>
        </div>

        <div class="info-row">
            <dt>{t('Aut_RegSte1Dup_3')}</dt>
            <dd>{midName || "—"}</dd>
        </div>

        <div class="info-row">
            <dt>{t('Aut_RegSte1Dup_4')}</dt>
            <dd>{persInn || "—"}</dd>
        </div>

        <div class="info-row">
            <dt>{t('Aut_RegSte1Dup_5')}</dt>
            <dd>{snils || "—"}</dd>
        </div>

        <div class="info-row">
            <dt>{t('Aut_RegSte1Dup_6')}</dt>
            <dd>{compInn || "—"}</dd>
        </div>

        <div class="info-row">
            <dt>{t('Aut_RegSte1Dup_7')}</dt>
            <dd>{kpp || "—"}</dd>
        </div>

        <div class="info-row">
            <dt>{t('Aut_RegSte1Dup_8')}</dt>
            <dd>{phone || "—"}</dd>
        </div>

        <div class="info-row">
            <dt>{t('Aut_RegSte1Dup_9')}</dt>
            <dd>{email || "—"}</dd>
        </div>
    </dl>
</div>