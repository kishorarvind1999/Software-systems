Configuration {
    PedalMappings {
        mapping "Pedal1" -> "Unused"
        mapping "Pedal2" -> "LowDose"
        mapping "Pedal3" -> "HighDose"
    }
    ProjectionOrder {
        sequence "View1" -> "View2" -> "View3"
    }
    DynamicLogic {
        ignore "Pedal1" if "Pedal2"
    }
}
