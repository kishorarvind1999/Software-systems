Configuration {
    PedalMappings {
        mapping "Pedal1" -> "LowDose"
        mapping "Pedal2" -> "HighDose"
        mapping "Pedal3" -> "Unused"
    }
    ProjectionOrder {
        sequence "View1" -> "View2"
    }
    DynamicLogic {
        override "HighDose" over "LowDose"
    }
}
