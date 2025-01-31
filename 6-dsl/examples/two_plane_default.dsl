Configuration {
    PedalMappings {
        mapping "Pedal1" -> "LowDose_Frontal"
        mapping "Pedal2" -> "LowDose_Lateral"
    }
    ProjectionOrder {
        sequence "Frontal" -> "Lateral"
    }
    DynamicLogic {
        combine "LowDose_Frontal" with "LowDose_Lateral" as "Biplane"
    }
}
