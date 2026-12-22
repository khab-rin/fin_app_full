<script lang='ts'>
    import { onMount } from "svelte";
    import {writeFile} from "@tauri-apps/plugin-fs";
    import {save} from "@tauri-apps/plugin-dialog";
    
    import {currAuthStep} from "$lib/models/Auth/AuthStep.svelte";

    import type {AuthStep} from "$lib/models/rustModels/AuthStep";
    import { AuthStepType } from "$lib/models/Auth/AuthValues";
	import {t} from "$lib/models/Lang";


    let isSaved = $state({
        doc: false,
        json: false
    });

    let filePath = $state({
        doc: "",
        json: ""
    });

    let fileNames = {
        doc: "",
        json: ""
    };


    let docFileBytesArray: Uint8Array | null = null;
    let jsonFileByteArray: Uint8Array | null = null;


    async function saveDoc(file: Uint8Array | null, fileType: 'doc' | 'json') {
        if (!file) {
            console.error("Ошибка: Попытка сохранить пустой файл (null)");
            return;
        }

        if (isSaved[fileType]) return;
        isSaved[fileType] = true;

        try {
            const path = await save({
                title: t('Aut_RegSte1Suc_4'), // Сохранить файл | Save file
                defaultPath: fileNames[fileType],
                filters: [{name: t('Aut_RegSte1Suc_5'), extensions: [fileType]}] // Документы | Documents

            });
            if (path) {
                await writeFile(path, file);
                filePath[fileType] = path;
            } else {
                isSaved[fileType] = false;
            }
            
        } catch (err) {
            console.error("FILE SAVING FAILED, ERROR = ", err);
            const nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            isSaved[fileType] = false;
            currAuthStep.step = nextStep;
        }
    }

    onMount(async() => {
        if (AuthStepType.RegisterStep1Success in currAuthStep.step) {
            const data = currAuthStep.step.RegisterStep1Success;

            fileNames.doc = data.doc_name;
            fileNames.json = data.json_name;

            docFileBytesArray = new Uint8Array(data.doc_file);
            jsonFileByteArray = new Uint8Array(data.json_file);
        } else {    
            const nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            console.error("System Logic Error, wrong current step");
            currAuthStep.step = nextStep;         
        }
    });

</script>

<section class='w-40 s-self-l'>
    <div class='w-v100'>
        <label class='label-close' for='AuthStep2docFile'>
            {t("Aut_RegSte1Suc_0")} <!-- Сохранить файл в формате doc | Save file in doc format -->
        </label>
        <input
            id='AuthStep2docFile'
            type='text'
            value={filePath.doc}
            class='input-gr'
        >
        <button
            type='button'
            class='but-gr'
            onclick={() => saveDoc(docFileBytesArray, 'doc')}
            disabled={isSaved['doc']}
        >
            <span class='x-self-c'>
				{t("Aut_RegSte1Suc_1")} <!-- Сохранить | Save -->
			</span>
        </button>
    </div>
</section>

<section class='w-40 s-self-l'>
    <div class='w-v100'>
        <label class='label-close' for='AuthStep2jsonFile'>
            {t("Aut_RegSte1Suc_2")} <!-- Сохранить файл в формате json | Save file in json format -->
        </label>
        <input
			class='input-gr'
            id='AuthStep2jsonFile'
            type='text'
            value={filePath.json}
        >
        <button
            type='button'
            class='but-gr'
            onclick={() => saveDoc(jsonFileByteArray, 'json')}
            disabled={isSaved['json']}
        >
			<span class='x-self-c'>
				{t("Aut_RegSte1Suc_3")} <!-- Сохранить | Save -->
			</span>
           
        </button>
    </div>


</section>
