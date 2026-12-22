<script lang='ts'>

    import {onMount} from "svelte";
    import { invoke } from "@tauri-apps/api/core";
	import {dialogBackdrop} from '$lib/rules/dialogBorders'

	import { pageManager } from "$lib/models/MainManager/MainManager.svelte";
    import { currAuthStep } from "$lib/models/Auth/AuthStep.svelte";
    import type { AuthStep } from '$lib/models/rustModels/AuthStep';
	import {t} from "$lib/models/Lang";

	import {fitText} from '$lib/rules/text';

    let IsPushed = $state(false);

    let currNick = $state("");

    function openAccountsModal(id: string) {
        (document.getElementById(id) as HTMLDialogElement)?.showModal();
    }

    function selectElem(id: string, value: string): string {
		(document.getElementById(id) as HTMLDialogElement)?.close()
		return value;
	}

    async function call_nick_handle(selectedNick: string) {
        if (IsPushed) return;
        
        IsPushed = true;
        
        try {
            let nextStep = await invoke<AuthStep>('cmd_session_by_nick', { nick: selectedNick });
			pageManager.compName = await invoke<string>("cmd_get_comp_name", {});
            IsPushed = false;
            currAuthStep.step = nextStep;
        } catch (err) {
            let nextStep: AuthStep = { 
                TryLater: { text: "ClientApiSystemError"} 
            };
            console.error("ОШИБКА В call_nick_handle:", err);
            IsPushed = false; 
            currAuthStep.step = nextStep;
        }
    }

    onMount(async() => {
        try {
            currAuthStep.nick_names = await invoke<string []>('cmd_get_nick_names');
            if (currAuthStep.nick_names.length == 0) {
                let nextStep: AuthStep = {Password: {text: "NewUserInSystem"}};
                currAuthStep.step = nextStep;
            }
        } catch(err) {
            console.error("NicnName page FAILED BY 'cmd_get_nick_names, err = ", err);
            const nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            currAuthStep.step = nextStep;
        }
    });

</script>


<dialog
	class="dial-t-l"
	id="AuthNickNames"
	onclick={dialogBackdrop}
>
	<div class="w-100">
		<span class="v-w100 x-self-c x-cont-ce">
			{t('Aut_NicNam_0')} <!-- Выберите пользователя | Select user -->
		</span>
	</div>
	{#if currAuthStep.nick_names.length > 0}
		{#each currAuthStep.nick_names as nickName}
			<div class="w100">
				<button
					class="but-ye"
					type="button"
					disabled={false}
					onclick={()=> {currNick=selectElem("AuthNickNames", nickName)}}
				>
					<span
						class="x-self-c t-fill" use:fitText
					>
						{nickName}
					</span>
				</button>
			</div>
		{/each}	
	{:else}
		<div class="w-100">
			<p>{t('Aut_NicNam_1')}</p> <!-- На этом устройстве еще нет сохраненных аккаунтов | There are no saved accounts on this device yet -->
		</div>
	{/if}

	<div class="w-100">
		<div class="w-v100">
			<button
				type="button"
				class="but-ye"
				onclick={()=> {
					selectElem("AuthNickNames", "")
				}}
			>
				{t('Aut_NicNam_2')} <!-- Отмена | Cancel -->
			</button>
		</div>
	</div>
</dialog>


<div class="w-100">
    <button
        type="button"
        class="but-gr"
        disabled={IsPushed}
        
        onclick={()=>{openAccountsModal("AuthNickNames")}}
    >

        <span class="x-self-c text-fill">
            {#if currNick}
				{t('Aut_NicNam_3')} {currNick} <!-- Текущий выбор - | Current selection - -->
			{:else}
				{t('Aut_NicNam_4')} <!-- Выберите пользователя | Select user -->
			{/if}
        </span>
    </button>
</div>


<div class="w-100">
	<button 
		type="button" 
		class="but-gr" 
		disabled={!currNick || IsPushed}
		onclick={() => call_nick_handle(currNick)}
	>	
		{#if IsPushed}
			<span class="loading-content">
				<span class="loading-spinner"></span>
				{t('Aut_NicNam_5')} <!-- Подключение... | Connecting... -->
			</span>
		{:else}
			<span class="x-self-c">{t('Aut_NicNam_6')} {currNick}</span> <!-- Войти как | Log in as -->
		{/if}
	</button>
</div>

