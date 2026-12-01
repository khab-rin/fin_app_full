<script lang="ts">
    import { onMount } from "svelte";

    import { currAuthStep } from "$lib/models/Auth/AuthStep.svelte";
    
    import type {AuthStep} from "$lib/models/rustModels/AuthStep";

    onMount(async() => {
        try {
			await currAuthStep.init();
            if (currAuthStep.nick_names.length == 0) {
                let nextStep: AuthStep = {Password: {text: "NewUserInSystem"}};
                currAuthStep.step = nextStep;
            } else {
                let nextStep: AuthStep = {NickName: {text: "InitInfo"}};
                currAuthStep.step = nextStep;
            }
        } catch (err) {
            console.error("Error:", err);
            const nextStep: AuthStep = {TryLater: {text: "ClientApiSystemError"}};
            currAuthStep.step = nextStep;
        }
    });

</script>
