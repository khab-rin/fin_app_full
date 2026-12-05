use serde::{Deserialize, Serialize};
use strum::{AsRefStr, Display, EnumString};

#[derive(
    Debug,
    Clone,
    Eq,
    PartialEq,
    Hash,
    Serialize,
    Deserialize,
    sqlx::Type,
    EnumString,
    Display,
    AsRefStr,
    ts_rs::TS
)]
#[sqlx(type_name = "TEXT")]
pub enum Account {
    // Раздел I. Внеоборотные активы
    #[strum(serialize = "01")]
    #[serde(rename = "01")]
    #[sqlx(rename = "01")]
    PPE,

    #[strum(serialize = "02")]
    #[serde(rename = "02")]
    #[sqlx(rename = "02")]
    Depreciation,

    #[strum(serialize = "03")]
    #[serde(rename = "03")]
    #[sqlx(rename = "03")]
    InvestmentProperty,

    #[strum(serialize = "04")]
    #[serde(rename = "04")]
    #[sqlx(rename = "04")]
    Intangibles,

    #[strum(serialize = "05")]
    #[serde(rename = "05")]
    #[sqlx(rename = "05")]
    IntangAmort,

    #[strum(serialize = "06")]
    #[serde(rename = "06")]
    #[sqlx(rename = "06")]
    RnD,

    #[strum(serialize = "07")]
    #[serde(rename = "07")]
    #[sqlx(rename = "07")]
    InstallEquipment,

    #[strum(serialize = "08")]
    #[serde(rename = "08")]
    #[sqlx(rename = "08")]
    CAPEX,

    #[strum(serialize = "09")]
    #[serde(rename = "09")]
    #[sqlx(rename = "09")]
    TaxAssets,

    // Раздел II. Производственные запасы
    #[strum(serialize = "10")]
    #[serde(rename = "10")]
    #[sqlx(rename = "10")]
    Materials,

    #[strum(serialize = "11")]
    #[serde(rename = "11")]
    #[sqlx(rename = "11")]
    Animals,

    #[strum(serialize = "14")]
    #[serde(rename = "14")]
    #[sqlx(rename = "14")]
    InventoryReserve,

    #[strum(serialize = "15")]
    #[serde(rename = "15")]
    #[sqlx(rename = "15")]
    MaterialPurchases,

    #[strum(serialize = "16")]
    #[serde(rename = "16")]
    #[sqlx(rename = "16")]
    MaterialVariances,

    #[strum(serialize = "19")]
    #[serde(rename = "19")]
    #[sqlx(rename = "19")]
    InputVAT,

    // Раздел III. Затраты на производство
    #[strum(serialize = "20")]
    #[serde(rename = "20")]
    #[sqlx(rename = "20")]
    MainProduction,

    #[strum(serialize = "21")]
    #[serde(rename = "21")]
    #[sqlx(rename = "21")]
    SemiFinished,

    #[strum(serialize = "23")]
    #[serde(rename = "23")]
    #[sqlx(rename = "23")]
    SupportServices,

    #[strum(serialize = "25")]
    #[serde(rename = "25")]
    #[sqlx(rename = "25")]
    FactoryOverhead,

    #[strum(serialize = "26")]
    #[serde(rename = "26")]
    #[sqlx(rename = "26")]
    GeneralOverhead,

    #[strum(serialize = "28")]
    #[serde(rename = "28")]
    #[sqlx(rename = "28")]
    ProductionDefects,

    #[strum(serialize = "29")]
    #[serde(rename = "29")]
    #[sqlx(rename = "29")]
    SocialFacilities,

    // Раздел IV. Готовая продукция и товары
    #[strum(serialize = "40")]
    #[serde(rename = "40")]
    #[sqlx(rename = "40")]
    Products,

    #[strum(serialize = "41")]
    #[serde(rename = "41")]
    #[sqlx(rename = "41")]
    Goods,

    #[strum(serialize = "42")]
    #[serde(rename = "42")]
    #[sqlx(rename = "42")]
    TradingMargin,

    #[strum(serialize = "43")]
    #[serde(rename = "43")]
    #[sqlx(rename = "43")]
    FinishedGoods,

    #[strum(serialize = "44")]
    #[serde(rename = "44")]
    #[sqlx(rename = "44")]
    SellingExpenses,

    #[strum(serialize = "45")]
    #[serde(rename = "45")]
    #[sqlx(rename = "45")]
    ShippedGoods,

    #[strum(serialize = "46")]
    #[serde(rename = "46")]
    #[sqlx(rename = "46")]
    CompletedContractStages,

    // Раздел V. Денежные средства
    #[strum(serialize = "50")]
    #[serde(rename = "50")]
    #[sqlx(rename = "50")]
    Cash,

    #[strum(serialize = "50.01")]
    #[serde(rename = "50.01")]
    #[sqlx(rename = "50.01")]
    CashInHand,

    #[strum(serialize = "50.02")]
    #[serde(rename = "50.02")]
    #[sqlx(rename = "50.02")]
    OperatingCash,

    #[strum(serialize = "50.03")]
    #[serde(rename = "50.03")]
    #[sqlx(rename = "50.03")]
    MonetaryDocuments,

    #[strum(serialize = "51")]
    #[serde(rename = "51")]
    #[sqlx(rename = "51")]
    BankAcc,

    #[strum(serialize = "52")]
    #[serde(rename = "52")]
    #[sqlx(rename = "52")]
    ForBankAcc,

    #[strum(serialize = "55")]
    #[serde(rename = "55")]
    #[sqlx(rename = "55")]
    SpecBankAcc,

    #[strum(serialize = "57")]
    #[serde(rename = "57")]
    #[sqlx(rename = "57")]
    TransfersInTransit,

    #[strum(serialize = "58")]
    #[serde(rename = "58")]
    #[sqlx(rename = "58")]
    FinancialInvestments,

    #[strum(serialize = "59")]
    #[serde(rename = "59")]
    #[sqlx(rename = "59")]
    InvestmentReserve,

    // Раздел VI. Расчеты
    #[strum(serialize = "60")]
    #[serde(rename = "60")]
    #[sqlx(rename = "60")]
    Vendors,

    #[strum(serialize = "62")]
    #[serde(rename = "62")]
    #[sqlx(rename = "62")]
    Customers,

    #[strum(serialize = "63")]
    #[serde(rename = "63")]
    #[sqlx(rename = "63")]
    BadDebtReserve,

    #[strum(serialize = "66")]
    #[serde(rename = "66")]
    #[sqlx(rename = "66")]
    ShortLoans,

    #[strum(serialize = "67")]
    #[serde(rename = "67")]
    #[sqlx(rename = "67")]
    LongLoans,

    #[strum(serialize = "68")]
    #[serde(rename = "68")]
    #[sqlx(rename = "68")]
    Taxes,

    #[strum(serialize = "69")]
    #[serde(rename = "69")]
    #[sqlx(rename = "69")]
    Social,

    #[strum(serialize = "70")]
    #[serde(rename = "70")]
    #[sqlx(rename = "70")]
    Payroll,

    #[strum(serialize = "71")]
    #[serde(rename = "71")]
    #[sqlx(rename = "71")]
    Advances,

    #[strum(serialize = "73")]
    #[serde(rename = "73")]
    #[sqlx(rename = "73")]
    OtherPayrollTransactions,

    #[strum(serialize = "75")]
    #[serde(rename = "75")]
    #[sqlx(rename = "75")]
    OwnerSettlements,

    #[strum(serialize = "76")]
    #[serde(rename = "76")]
    #[sqlx(rename = "76")]
    OtherPayables,

    #[strum(serialize = "77")]
    #[serde(rename = "77")]
    #[sqlx(rename = "77")]
    DeferredTaxLiabilities,

    #[strum(serialize = "79")]
    #[serde(rename = "79")]
    #[sqlx(rename = "79")]
    InternalSettlements,

    // Раздел VII. Капитал
    #[strum(serialize = "80")]
    #[serde(rename = "80")]
    #[sqlx(rename = "80")]
    EquityCapital,

    #[strum(serialize = "81")]
    #[serde(rename = "81")]
    #[sqlx(rename = "81")]
    TreasuryStock,

    #[strum(serialize = "82")]
    #[serde(rename = "82")]
    #[sqlx(rename = "82")]
    ReserveCapital,

    #[strum(serialize = "83")]
    #[serde(rename = "83")]
    #[sqlx(rename = "83")]
    AdditionalCapital,

    #[strum(serialize = "84")]
    #[serde(rename = "84")]
    #[sqlx(rename = "84")]
    RetainedProfit,

    #[strum(serialize = "86")]
    #[serde(rename = "86")]
    #[sqlx(rename = "86")]
    TargetedFinancing,

    // Раздел VIII. Финансовые результаты
    #[strum(serialize = "90")]
    #[serde(rename = "90")]
    #[sqlx(rename = "90")]
    Revenue,

    #[strum(serialize = "91")]
    #[serde(rename = "91")]
    #[sqlx(rename = "91")]
    OtherIncome,

    #[strum(serialize = "94")]
    #[serde(rename = "94")]
    #[sqlx(rename = "94")]
    ShortagesAndLosses,

    #[strum(serialize = "96")]
    #[serde(rename = "96")]
    #[sqlx(rename = "96")]
    Provisions,

    #[strum(serialize = "97")]
    #[serde(rename = "97")]
    #[sqlx(rename = "97")]
    DeferredExpenses,

    #[strum(serialize = "98")]
    #[serde(rename = "98")]
    #[sqlx(rename = "98")]
    DeferredIncome,

    #[strum(serialize = "99")]
    #[serde(rename = "99")]
    #[sqlx(rename = "99")]
    FinancialResults,
}

impl Account {
    pub fn info(self) -> AccInfo {
		match self {
			// Раздел I. Внеоборотные активы
			Account::PPE => AccInfo {
				num: 1,
				ru: "Основные средства",
				en: "Property, plant and equipment",
			},
			Account::Depreciation => AccInfo {
				num: 2,
				ru: "Амортизация основных средств",
				en: "Depreciation of property, plant and equipment",
			},
			Account::InvestmentProperty => AccInfo {
				num: 3,
				ru: "Доходные вложения в материальные ценности",
				en: "Investment property",
			},
			Account::Intangibles => AccInfo {
				num: 4,
				ru: "Нематериальные активы",
				en: "Intangible assets",
			},
			Account::IntangAmort => AccInfo {
				num: 5,
				ru: "Амортизация нематериальных активов",
				en: "Amortization of intangible assets",
			},
			Account::RnD => AccInfo {
				num: 6,
				ru: "Расходы на научно-исследовательские, опытно-конструкторские и технологические работы",
				en: "Research and development expenses",
			},
			Account::InstallEquipment => AccInfo {
				num: 7,
				ru: "Оборудование к установке",
				en: "Equipment for installation",
			},
			Account::CAPEX => AccInfo {
				num: 8,
				ru: "Вложения во внеоборотные активы",
				en: "Investments in non-current assets",
			},
			Account::TaxAssets => AccInfo {
				num: 9,
				ru: "Отложенные налоговые активы",
				en: "Deferred tax assets",
			},

			// Раздел II. Производственные запасы
			Account::Materials => AccInfo {
				num: 10,
				ru: "Материалы",
				en: "Raw materials and supplies",
			},
			Account::Animals => AccInfo {
				num: 11,
				ru: "Животные на выращивании и откорме",
				en: "Animals in growing and fattening",
			},
			Account::InventoryReserve => AccInfo {
				num: 14,
				ru: "Резервы под снижение стоимости материальных ценностей",
				en: "Allowance for inventory write-down",
			},
			Account::MaterialPurchases => AccInfo {
				num: 15,
				ru: "Заготовление и приобретение материальных ценностей",
				en: "Procurement and acquisition of materials",
			},
			Account::MaterialVariances => AccInfo {
				num: 16,
				ru: "Отклонение в стоимости материальных ценностей",
				en: "Material cost variances",
			},
			Account::InputVAT => AccInfo {
				num: 19,
				ru: "Налог на добавленную стоимость по приобретенным ценностям",
				en: "Input VAT on acquired assets",
			},
			// Раздел III. Затраты на производство
			Account::MainProduction => AccInfo {
				num: 20,
				ru: "Основное производство",
				en: "Main production (Work in progress)",
			},
			Account::SemiFinished => AccInfo {
				num: 21,
				ru: "Полуфабрикаты собственного производства",
				en: "Semi-finished goods of own production",
			},
			Account::SupportServices => AccInfo {
				num: 23,
				ru: "Вспомогательные производства",
				en: "Auxiliary production",
			},
			Account::FactoryOverhead => AccInfo {
				num: 25,
				ru: "Общепроизводственные расходы",
				en: "Manufacturing overhead",
			},
			Account::GeneralOverhead => AccInfo {
				num: 26,
				ru: "Общехозяйственные расходы",
				en: "General and administrative expenses",
			},
			Account::ProductionDefects => AccInfo {
				num: 28,
				ru: "Брак в производстве",
				en: "Spoilage and defects in production",
			},
			Account::SocialFacilities => AccInfo {
				num: 29,
				ru: "Обслуживающие производства и хозяйства",
				en: "Service industries and facilities",
			},
			// Раздел IV. Готовая продукция и товары
			Account::Products => AccInfo {
				num: 40,
				ru: "Выпуск продукции (работ, услуг)",
				en: "Output of products (works, services)",
			},
			Account::Goods => AccInfo {
				num: 41,
				ru: "Товары",
				en: "Goods for resale",
			},
			Account::TradingMargin => AccInfo {
				num: 42,
				ru: "Торговая наценка",
				en: "Trade margin",
			},
			Account::FinishedGoods => AccInfo {
				num: 43,
				ru: "Готовая продукция",
				en: "Finished goods",
			},
			Account::SellingExpenses => AccInfo {
				num: 44,
				ru: "Расходы на продажу",
				en: "Selling expenses",
			},
			Account::ShippedGoods => AccInfo {
				num: 45,
				ru: "Товары отгруженные",
				en: "Goods shipped",
			},
			Account::CompletedContractStages => AccInfo {
				num: 46,
				ru: "Выполненные этапы по незавершенным работам",
				en: "Completed stages of work in progress",
			},

			// Раздел V. Денежные средства
			Account::Cash => AccInfo {
				num: 50,
				ru: "Касса",
				en: "Cash on hand",
			},
			Account::CashInHand => AccInfo {
				num: 50,
				ru: "Касса организации",
				en: "Company cash desk",
			},
			Account::OperatingCash => AccInfo {
				num: 50,
				ru: "Операционная касса",
				en: "Operating cash desk",
			},
			Account::MonetaryDocuments => AccInfo {
				num: 50,
				ru: "Денежные документы",
				en: "Monetary documents",
			},
			Account::BankAcc => AccInfo {
				num: 51,
				ru: "Расчетные счета",
				en: "Settlement bank accounts",
			},
			Account::ForBankAcc => AccInfo {
				num: 52,
				ru: "Валютные счета",
				en: "Foreign currency accounts",
			},
			Account::SpecBankAcc => AccInfo {
				num: 55,
				ru: "Специальные счета в банках",
				en: "Special bank accounts",
			},
			Account::TransfersInTransit => AccInfo {
				num: 57,
				ru: "Переводы в пути",
				en: "Transfers in transit",
			},
			Account::FinancialInvestments => AccInfo {
				num: 58,
				ru: "Финансовые вложения",
				en: "Financial investments",
			},
			Account::InvestmentReserve => AccInfo {
				num: 59,
				ru: "Резервы под обесценение финансовых вложений",
				en: "Allowance for impairment of financial investments",
			},

			// Раздел VI. Расчеты
			Account::Vendors => AccInfo {
				num: 60,
				ru: "Расчеты с поставщиками и подрядчиками",
				en: "Settlements with suppliers and contractors",
			},
			Account::Customers => AccInfo {
				num: 62,
				ru: "Расчеты с покупателями и заказчиками",
				en: "Settlements with buyers and customers",
			},
			Account::BadDebtReserve => AccInfo {
				num: 63,
				ru: "Резервы по сомнительным долгам",
				en: "Allowance for doubtful debts",
			},
			Account::ShortLoans => AccInfo {
				num: 66,
				ru: "Расчеты по краткосрочным кредитам и займам",
				en: "Short-term loans and borrowings",
			},
			Account::LongLoans => AccInfo {
				num: 67,
				ru: "Расчеты по долгосрочным кредитам и займам",
				en: "Long-term loans and borrowings",
			},
			Account::Taxes => AccInfo {
				num: 68,
				ru: "Расчеты по налогам и сборам",
				en: "Taxes and levies payable",
			},
			Account::Social => AccInfo {
				num: 69,
				ru: "Расчеты по социальному страхованию и обеспечению",
				en: "Social insurance and security settlements",
			},
			Account::Payroll => AccInfo {
				num: 70,
				ru: "Расчеты с персоналом по оплате труда",
				en: "Payroll settlements with employees",
			},
			Account::Advances => AccInfo {
				num: 71,
				ru: "Расчеты с подотчетными лицами",
				en: "Settlements with accountable persons",
			},
			Account::OtherPayrollTransactions => AccInfo {
				num: 73,
				ru: "Расчеты с персоналом по прочим операциям",
				en: "Settlements with personnel on other operations",
			},
			Account::OwnerSettlements => AccInfo {
				num: 75,
				ru: "Расчеты с учредителями",
				en: "Settlements with founders (owners)",
			},
			Account::OtherPayables => AccInfo {
				num: 76,
				ru: "Расчеты с разными дебиторами и кредиторами",
				en: "Settlements with sundry debtors and creditors",
			},
			Account::DeferredTaxLiabilities => AccInfo {
				num: 77,
				ru: "Отложенные налоговые обязательства",
				en: "Deferred tax liabilities",
			},
			Account::InternalSettlements => AccInfo {
				num: 79,
				ru: "Внутрихозяйственные расчеты",
				en: "Intra-company settlements",
			},
			// Раздел VII. Капитал
						// Раздел VII. Капитал
			Account::EquityCapital => AccInfo {
				num: 80,
				ru: "Уставный капитал",
				en: "Authorized (share) capital",
			},
			Account::TreasuryStock => AccInfo {
				num: 81,
				ru: "Собственные доли (акции)",
				en: "Treasury shares (own equity interests)",
			},
			Account::ReserveCapital => AccInfo {
				num: 82,
				ru: "Резервный капитал",
				en: "Reserve capital",
			},
			Account::AdditionalCapital => AccInfo {
				num: 83,
				ru: "Добавочный капитал",
				en: "Additional paid-in capital",
			},
			Account::RetainedProfit => AccInfo {
				num: 84,
				ru: "Нераспределенная прибыль (непокрытый убыток)",
				en: "Retained earnings (accumulated loss)",
			},
			Account::TargetedFinancing => AccInfo {
				num: 86,
				ru: "Целевое финансирование",
				en: "Targeted financing",
			},

			// Раздел VIII. Финансовые результаты
						// Раздел VIII. Финансовые результаты
			Account::Revenue => AccInfo {
				num: 90,
				ru: "Продажи",
				en: "Sales (Revenue)",
			},
			Account::OtherIncome => AccInfo {
				num: 91,
				ru: "Прочие доходы и расходы",
				en: "Other income and expenses",
			},
			Account::ShortagesAndLosses => AccInfo {
				num: 94,
				ru: "Недостачи и потери от порчи ценностей",
				en: "Shortages and losses from damage to valuables",
			},
			Account::Provisions => AccInfo {
				num: 96,
				ru: "Резервы предстоящих расходов",
				en: "Provisions for future expenses",
			},
			Account::DeferredExpenses => AccInfo {
				num: 97,
				ru: "Расходы будущих периодов",
				en: "Deferred expenses (Prepaid expenses)",
			},
			Account::DeferredIncome => AccInfo {
				num: 98,
				ru: "Доходы будущих периодов",
				en: "Deferred income (Unearned revenue)",
			},
			Account::FinancialResults => AccInfo {
				num: 99,
				ru: "Прибыли и убытки",
				en: "Profits and losses",
			},
		}
	}

    pub const fn get_correspondents(&self) -> &'static [Account] {
        match self {
            // Раздел I. Внеоборотные активы
            Account::PPE => &[
                Account::CAPEX,
                Account::EquityCapital,
                Account::FinancialResults,
                Account::Vendors,
                Account::OtherIncome,
            ],
            Account::Depreciation => &[
                Account::MainProduction,
                Account::SupportServices,
                Account::FactoryOverhead,
                Account::GeneralOverhead,
                Account::SellingExpenses,
                Account::SocialFacilities,
                Account::PPE,
            ],
            Account::InvestmentProperty => &[
                Account::CAPEX,
                Account::OtherIncome,
                Account::Vendors,
            ],
            Account::Intangibles => &[
                Account::CAPEX,
                Account::EquityCapital,
                Account::OtherIncome,
            ],
            Account::IntangAmort => &[
                Account::MainProduction,
                Account::FactoryOverhead,
                Account::GeneralOverhead,
                Account::SellingExpenses,
                Account::Intangibles,
            ],
            Account::RnD => &[
                Account::CAPEX,
                Account::MainProduction,
                Account::GeneralOverhead,
            ],
            Account::InstallEquipment => &[
                Account::Vendors,
                Account::Advances,
                Account::CAPEX,
            ],
            Account::CAPEX => &[
                Account::Vendors,
                Account::Materials,
                Account::Payroll,
                Account::Social,
                Account::InstallEquipment,
                Account::PPE,
                Account::Intangibles,
            ],
            Account::TaxAssets => &[
                Account::Taxes,
                Account::FinancialResults,
            ],

            // Раздел II. Производственные запасы
            Account::Materials => &[
                Account::Vendors,
                Account::Advances,
                Account::MainProduction,
                Account::SupportServices,
                Account::FactoryOverhead,
                Account::GeneralOverhead,
                Account::OtherIncome,
            ],
            Account::Animals => &[
                Account::Vendors,
                Account::MainProduction,
                Account::OtherIncome,
            ],
            Account::InventoryReserve => &[
                Account::OtherIncome,
                Account::Materials,
            ],
            Account::MaterialPurchases => &[
                Account::Vendors,
                Account::Materials,
            ],
            Account::MaterialVariances => &[
                Account::MaterialPurchases,
                Account::MainProduction,
                Account::FactoryOverhead,
            ],
            Account::InputVAT => &[
                Account::Vendors,
                Account::OtherPayables,
                Account::Taxes,
            ],

            // Раздел III. Затраты на производство
            Account::MainProduction => &[
                Account::Materials,
                Account::Payroll,
                Account::Social,
                Account::Depreciation,
                Account::FactoryOverhead,
                Account::GeneralOverhead,
                Account::FinishedGoods,
                Account::Products,
            ],
            Account::SemiFinished => &[
                Account::MainProduction,
            ],
            Account::SupportServices => &[
                Account::Materials,
                Account::Payroll,
                Account::Social,
                Account::MainProduction,
                Account::FactoryOverhead,
            ],
            Account::FactoryOverhead => &[
                Account::Materials,
                Account::Payroll,
                Account::Social,
                Account::Depreciation,
                Account::MainProduction,
            ],
            Account::GeneralOverhead => &[
                Account::Materials,
                Account::Payroll,
                Account::Social,
                Account::Depreciation,
                Account::MainProduction,
                Account::Revenue,
            ],
            Account::ProductionDefects => &[
                Account::MainProduction,
                Account::Materials,
                Account::Payroll,
                Account::OtherPayables,
            ],
            Account::SocialFacilities => &[
                Account::Materials,
                Account::Payroll,
                Account::Social,
                Account::Depreciation,
                Account::OtherIncome,
            ],

            // Раздел IV. Готовая продукция и товары
            Account::Products => &[
                Account::MainProduction,
                Account::FinishedGoods,
            ],
            Account::Goods => &[
                Account::Vendors,
                Account::Advances,
                Account::Revenue,
            ],
            Account::TradingMargin => &[
                Account::Goods,
                Account::Revenue,
            ],
            Account::FinishedGoods => &[
                Account::MainProduction,
                Account::Products,
                Account::Revenue,
                Account::ShippedGoods,
            ],
            Account::SellingExpenses => &[
                Account::Materials,
                Account::Payroll,
                Account::Social,
                Account::Vendors,
                Account::Revenue,
            ],
            Account::ShippedGoods => &[
                Account::FinishedGoods,
                Account::Goods,
                Account::Revenue,
            ],
            Account::CompletedContractStages => &[
                Account::MainProduction,
                Account::Customers,
            ],

            // Раздел V. Денежные средства
            Account::Cash | Account::CashInHand | Account::OperatingCash | Account::MonetaryDocuments => &[
                Account::BankAcc,
                Account::Customers,
                Account::Advances,
                Account::Payroll,
                Account::OtherPayrollTransactions,
            ],
            Account::BankAcc => &[
				Account::BankAcc,
                Account::Customers,
                Account::Cash,
                Account::CashInHand,
                Account::Vendors,
                Account::Taxes,
                Account::Social,
                Account::Payroll,
                Account::ShortLoans,
                Account::LongLoans,
                Account::OtherPayables,
                Account::SpecBankAcc,
				Account::OtherIncome
            ],
            Account::ForBankAcc => &[
                Account::Customers,
                Account::BankAcc,
                Account::Vendors,
                Account::TransfersInTransit,
            ],
            Account::SpecBankAcc => &[
                Account::BankAcc,
                Account::Vendors,
                Account::ShortLoans,
            ],
            Account::TransfersInTransit => &[
                Account::BankAcc,
                Account::ForBankAcc,
                Account::Cash,
                Account::CashInHand,
            ],
            Account::FinancialInvestments => &[
                Account::BankAcc,
                Account::OtherIncome,
            ],
            Account::InvestmentReserve => &[
                Account::OtherIncome,
                Account::FinancialInvestments,
            ],

            // Раздел VI. Расчеты
            Account::Vendors => &[
                Account::BankAcc,
                Account::Cash,
                Account::CashInHand,
                Account::Materials,
                Account::Goods,
                Account::CAPEX,
                Account::GeneralOverhead,
                Account::InputVAT,
            ],
            Account::Customers => &[
                Account::Revenue,
                Account::BankAcc,
                Account::Cash,
                Account::CashInHand,
                Account::BadDebtReserve,
            ],
            Account::BadDebtReserve => &[
                Account::OtherIncome,
                Account::Customers,
            ],
            Account::ShortLoans => &[
                Account::BankAcc,
                Account::OtherIncome,
            ],
            Account::LongLoans => &[
                Account::BankAcc,
                Account::OtherIncome,
            ],
            Account::Taxes => &[
                Account::MainProduction,
                Account::GeneralOverhead,
                Account::Payroll,
                Account::Revenue,
                Account::OtherIncome,
                Account::BankAcc,
                Account::InputVAT,
            ],
            Account::Social => &[
                Account::Payroll,
                Account::MainProduction,
                Account::FactoryOverhead,
                Account::GeneralOverhead,
                Account::BankAcc,
            ],
            Account::Payroll => &[
                Account::MainProduction,
                Account::FactoryOverhead,
                Account::GeneralOverhead,
                Account::SellingExpenses,
                Account::BankAcc,
                Account::Cash,
                Account::CashInHand,
                Account::Taxes,
            ],
            Account::Advances => &[
                Account::BankAcc,
                Account::Cash,
                Account::CashInHand,
                Account::Materials,
                Account::SellingExpenses,
                Account::GeneralOverhead,
            ],
            Account::OtherPayrollTransactions => &[
                Account::Cash,
                Account::CashInHand,
                Account::BankAcc,
                Account::OtherIncome,
            ],
            Account::OwnerSettlements => &[
                Account::EquityCapital,
                Account::BankAcc,
                Account::RetainedProfit,
            ],
            Account::OtherPayables => &[
                Account::BankAcc,
                Account::Cash,
                Account::CashInHand,
                Account::OtherIncome,
                Account::GeneralOverhead,
            ],
            Account::DeferredTaxLiabilities => &[
                Account::Taxes,
                Account::FinancialResults,
            ],
            Account::InternalSettlements => &[
                Account::BankAcc,
                Account::Materials,
                Account::PPE,
            ],

            // Раздел VII. Капитал
            Account::EquityCapital => &[
                Account::OwnerSettlements,
                Account::RetainedProfit,
            ],
            Account::TreasuryStock => &[
                Account::BankAcc,
                Account::EquityCapital,
            ],
            Account::ReserveCapital => &[
                Account::RetainedProfit,
                Account::EquityCapital,
            ],
            Account::AdditionalCapital => &[
                Account::PPE,
                Account::EquityCapital,
            ],
            Account::RetainedProfit => &[
                Account::FinancialResults,
                Account::ReserveCapital,
                Account::OwnerSettlements,
                Account::EquityCapital,
            ],
            Account::TargetedFinancing => &[
                Account::BankAcc,
                Account::DeferredIncome,
                Account::OtherIncome,
            ],

            // Раздел VIII. Финансовые результаты
            Account::Revenue => &[
                Account::FinishedGoods,
                Account::Goods,
                Account::SellingExpenses,
                Account::GeneralOverhead,
                Account::Taxes,
                Account::FinancialResults,
                Account::Customers,
            ],
            Account::OtherIncome => &[
                Account::PPE,
                Account::Materials,
                Account::Vendors,
                Account::BankAcc,
                Account::FinancialResults,
            ],
            Account::ShortagesAndLosses => &[
                Account::Materials,
                Account::Goods,
                Account::Advances,
                Account::OtherIncome,
            ],
            Account::Provisions => &[
                Account::MainProduction,
                Account::GeneralOverhead,
                Account::SellingExpenses,
                Account::Payroll,
            ],
            Account::DeferredExpenses => &[
                Account::Vendors,
                Account::BankAcc,
                Account::MainProduction,
                Account::GeneralOverhead,
            ],
            Account::DeferredIncome => &[
                Account::TargetedFinancing,
                Account::OtherIncome,
            ],
            Account::FinancialResults => &[
                Account::Revenue,
                Account::OtherIncome,
                Account::Taxes,
                Account::RetainedProfit,
            ],
        }
    }

    pub fn is_correct(&self, other: Account) -> bool {
        self.get_correspondents().contains(&other)
    }

    pub const fn acc_type(self) -> AccType {
        match self {
            // --- Активные счета ---
            // Раздел I
            Account::PPE
            | Account::InvestmentProperty
            | Account::Intangibles
            | Account::RnD
            | Account::InstallEquipment
            | Account::CAPEX
            | Account::TaxAssets
            // Раздел II
            | Account::Materials
            | Account::Animals
            | Account::MaterialPurchases
            | Account::InputVAT
            // Раздел III
            | Account::MainProduction
            | Account::SemiFinished
            | Account::SupportServices
            | Account::FactoryOverhead
            | Account::GeneralOverhead
            | Account::ProductionDefects
            | Account::SocialFacilities
            // Раздел IV
            | Account::Products
            | Account::Goods
            | Account::FinishedGoods
            | Account::SellingExpenses
            | Account::ShippedGoods
            | Account::CompletedContractStages
            // Раздел V
            | Account::Cash
            | Account::CashInHand
            | Account::OperatingCash
            | Account::MonetaryDocuments
            | Account::BankAcc
            | Account::ForBankAcc
            | Account::SpecBankAcc
            | Account::TransfersInTransit
            | Account::FinancialInvestments
            // Раздел VIII
            | Account::ShortagesAndLosses
            | Account::DeferredExpenses => AccType::Active,

            // --- Пассивные счета ---
            // Регулирующие/контрактивные и капитальные
            Account::Depreciation
            | Account::IntangAmort
            | Account::InventoryReserve
            | Account::TradingMargin
            | Account::InvestmentReserve
            | Account::EquityCapital
            | Account::ReserveCapital
            | Account::AdditionalCapital
            | Account::TargetedFinancing
            | Account::Provisions
            | Account::DeferredIncome => AccType::Passive,

            // --- Активно-пассивные (Dual) счета ---
            // Расчеты и финрезультаты
            Account::MaterialVariances
            | Account::Vendors
            | Account::Customers
            | Account::BadDebtReserve
            | Account::ShortLoans
            | Account::LongLoans
            | Account::Taxes
            | Account::Social
            | Account::Payroll
            | Account::Advances
            | Account::OtherPayrollTransactions
            | Account::OwnerSettlements
            | Account::OtherPayables
            | Account::DeferredTaxLiabilities
            | Account::InternalSettlements
            | Account::TreasuryStock
            | Account::RetainedProfit
            | Account::Revenue
            | Account::OtherIncome
            | Account::FinancialResults => AccType::Dual,
        }
    }
}


#[derive(Serialize, Deserialize, ts_rs::TS)]
pub struct AccInfo {
	num: i32,
	ru: &'static str,
	en: &'static str
}

pub enum AccType {
    Active,
    Passive,
    Dual
}

