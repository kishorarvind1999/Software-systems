Configuration {
    PedalMappings {
        mapping "Pedal1" -> "LowDose_Frontal"
        mapping "Pedal2" -> "HighDose_Frontal"
        mapping "Pedal3" -> "LowDose_Lateral"
        mapping "Pedal4" -> "HighDose_Lateral"
    }
    ProjectionOrder {
        sequence "Frontal" -> "Lateral"
    }
    DynamicLogic {
        override "HighDose_Frontal" over "LowDose_Frontal"
        override "HighDose_Lateral" over "LowDose_Lateral"
        combine "HighDose_Frontal" with "HighDose_Lateral" as "Biplane_HighDose"
        combine "LowDose_Frontal" with "LowDose_Lateral" as "Biplane_LowDose"
    }
}
