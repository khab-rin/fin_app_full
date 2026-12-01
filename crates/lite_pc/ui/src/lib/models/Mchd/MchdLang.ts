import type { Lang } from "../MainManager/MainManager.svelte";
import type { MchdInfo } from "../rustModels/MchdInfo";

export const mchdDict: Record<Lang, Record<MchdInfo, string>> = {
	Ru: {
		"BackApiError": "Критическая ошибка на серверной части приложения...",
		"BTBMchd": "Вы на этапе создания доверенности для электронного документооборота с контрагентами, внимательно заполните поля аналогично полям в личных и учредительных документах",
		"ClientServiceError": "Критическая ошибка на устройстве...",
		"ClientApiQueryError": "Ошибка при запросе в интернет, проверьте подключение к сети",
		"ConnectionError": "Ошибка соединения, пожалуйста попробуйте выключить ВПН",
		"Failed": "Произошла ошибка при загрузке данных, повторите попытку позже...",
		"FnsMchd": "Вы на этапе создания доверенности для сдачи отчетности в ФНС, внимательно заполните поля аналогично полям в личных и учредительных документах",
		"HomeMchd": "Вы на этапе создания доверенности для допуска к ветвям функционала данной системы, внимательно заполните поля аналогично полям в личных и учредительных документах",
		"LendMchd": "Выберите ранее созданный xml файл доверенности, отсоединенный фалй подписи руководителя организации и отправьте доверенность для регистрации в сервисе МЧД",
		"Loading": "Выберите действие с машиночитаемыми доверенностями. Вы можете создать и зарегистрировать МЧД на любое физ. лицо от имени организации указанной при регистрации в приложении",
		"Nothing": "",
		"SaveXmlDocFiles": "Сохраните доверенность в формате doc и xml. Ознакомьтесь с текстом доверенности. Если все верно рукодитель организации должен подписать xml файл подписью руководителя отсоединенным файлом. Затем переходит в раздел отправки МЧД на регистрацию",
		"ShowPowers": "Ознакомьтесь с вашими полномочиями",
		"SqlNeedSync": "Ошибка! Требуется синхронизация базы данных",
		"SuccessRegisterMchd": "Доверенность успешно зарегистрирована. Вы можете проверить её статус через сервис МЧД по указанному ниже номеру. Для этого сохраните этот номер. Для работы в системе данный номер сохранять нет необходимости, он подтягивается автоматически",
		"WrongPerson": "Введенные данные не соответствуют данным зарегистрированного пользователя",
		"WrongSignFile": "Различия в файле доверенности и подписанным файлом, загрузите xml файл доверенности и файл отсоединенной подписи к этой доверенности",
	},
	En: {
		"BackApiError": "Critical error on the server side of the application...",
		"BTBMchd": "You are at the stage of creating a power of attorney for electronic document flow with counterparties, carefully fill in the fields similar to the fields in personal and constituent documents",
		"ClientServiceError": "Critical error on the device...",
		"ClientApiQueryError": "Error when querying the Internet, check network connection",
		"ConnectionError": "Connection error, please try turning off VPN",
		"Failed": "An error occurred while loading data, please try again later...",
		"FnsMchd": "You are at the stage of creating a power of attorney for filing reports with the Federal Tax Service, carefully fill in the fields similar to the fields in personal and constituent documents",
		"HomeMchd": "You are at the stage of creating a power of attorney for access to the functionality branches of this system, carefully fill in the fields similar to the fields in personal and constituent documents",
		"LendMchd": "Select a previously created xml power of attorney file, a detached signature file of the organization's head and send the power of attorney for registration to the MCHD service",
		"Loading": "Select an action with machine-readable powers of attorney. You can create and register MCHD for any individual on behalf of the organization specified during registration in the application",
		"Nothing": "",
		"SaveXmlDocFiles": "Save the power of attorney in doc and xml format. Review the text of the power of attorney. If everything is correct, the head of the organization must sign the xml file with the head's signature as a detached file. Then proceed to the section for sending MCHD for registration",
		"ShowPowers": "Review your powers",
		"SqlNeedSync": "Error! Database synchronization required",
		"SuccessRegisterMchd": "The power of attorney has been successfully registered. You can check its status through the MCHD service using the number below. To do this, save this number. For working in the system, there is no need to save this number, it is automatically pulled up",
		"WrongPerson": "The entered data does not match the data of the registered user",
		"WrongSignFile": "Differences in the power of attorney file and the signed file, upload the xml power of attorney file and the detached signature file for this power of attorney",
	}
};