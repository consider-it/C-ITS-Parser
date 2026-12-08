// Copyright (c) 2026 consider it GmbH

#[cfg(test)]
mod tests {
    #[cfg(any(feature = "_cdd_2_2_1", feature = "_dsrc_2_2_1"))]
    use c_its_parser::standards::conversions::{ExtendedValueRange, ValueRange};

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn lat_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to degrees
        let test = cdd_2_2_1::etsi_its_cdd::Latitude(10_000_000);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_deg());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::Latitude(-100_000_000);
        assert_float_eq::assert_float_absolute_eq!(-10., test.as_deg());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::Latitude(420_000);
        assert_float_eq::assert_float_absolute_eq!(0.042, test.as_deg());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::Latitude::unavailable();
        assert_eq!(900_000_001, test.0);
        assert!(test.is_unavailable());

        // from degrees to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::Latitude(10_000_000),
            cdd_2_2_1::etsi_its_cdd::Latitude::from_deg(1.)
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::Latitude(100_000_000),
            cdd_2_2_1::etsi_its_cdd::Latitude::from_deg(10.)
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn long_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to degrees
        let test = cdd_2_2_1::etsi_its_cdd::Longitude(10_000_000);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_deg());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::Longitude(-100_000_000);
        assert_float_eq::assert_float_absolute_eq!(-10., test.as_deg());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::Longitude(420_000);
        assert_float_eq::assert_float_absolute_eq!(0.042, test.as_deg());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::Longitude::unavailable();
        assert_eq!(1_800_000_001, test.0);
        assert!(test.is_unavailable());

        // from degrees to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::Longitude(10_000_000),
            cdd_2_2_1::etsi_its_cdd::Longitude::from_deg(1.)
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::Longitude(100_000_000),
            cdd_2_2_1::etsi_its_cdd::Longitude::from_deg(10.)
        );
    }

    #[test]
    #[cfg(feature = "_dsrc_2_2_1")]
    fn offset_b09_test() {
        use c_its_parser::standards::dsrc_2_2_1;

        // from ETSI to meters
        let test = dsrc_2_2_1::etsi_its_dsrc::OffsetB09(100);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_meters());
        assert!(!test.is_unavailable());

        let test = dsrc_2_2_1::etsi_its_dsrc::OffsetB09(255);
        assert_float_eq::assert_float_absolute_eq!(2.55, test.as_meters());
        assert!(!test.is_unavailable());
        let test = dsrc_2_2_1::etsi_its_dsrc::OffsetB09(-255);
        assert_float_eq::assert_float_absolute_eq!(-2.55, test.as_meters());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = dsrc_2_2_1::etsi_its_dsrc::OffsetB09::unavailable();
        assert_eq!(-256, test.0);
        assert!(test.is_unavailable());

        // from meters to ETSI
        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::OffsetB09(100),
            dsrc_2_2_1::etsi_its_dsrc::OffsetB09::from_meters(1.).unwrap()
        );

        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::OffsetB09(255),
            dsrc_2_2_1::etsi_its_dsrc::OffsetB09::from_meters(2.55).unwrap()
        );
        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::OffsetB09(-255),
            dsrc_2_2_1::etsi_its_dsrc::OffsetB09::from_meters(-2.55).unwrap()
        );
        assert!(dsrc_2_2_1::etsi_its_dsrc::OffsetB09::from_meters(2.56).is_err());
        assert!(dsrc_2_2_1::etsi_its_dsrc::OffsetB09::from_meters(-2.55).is_ok());
        assert!(dsrc_2_2_1::etsi_its_dsrc::OffsetB09::from_meters(-2.56).is_err());

        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::OffsetB09(100),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "cpm_1")]
    fn distance_value_test() {
        use c_its_parser::standards::cpm_1;

        // from ETSI to meters
        let test = cpm_1::cpm_pdu_descriptions::DistanceValue(100);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_meters());
        assert_float_eq::assert_float_absolute_eq!(1., f32::from(test));

        let test = cpm_1::cpm_pdu_descriptions::DistanceValue(-250);
        assert_float_eq::assert_float_absolute_eq!(-2.5, test.as_meters());

        // from meters to ETSI
        assert_eq!(
            cpm_1::cpm_pdu_descriptions::DistanceValue(100),
            cpm_1::cpm_pdu_descriptions::DistanceValue::from_meters(1.).unwrap()
        );
        assert!(cpm_1::cpm_pdu_descriptions::DistanceValue::from_meters(1327.67).is_ok());
        assert!(cpm_1::cpm_pdu_descriptions::DistanceValue::from_meters(1327.68).is_err());
        assert!(cpm_1::cpm_pdu_descriptions::DistanceValue::from_meters(-1327.68).is_ok());
        assert!(cpm_1::cpm_pdu_descriptions::DistanceValue::from_meters(-1328.69).is_err());

        assert_eq!(
            cpm_1::cpm_pdu_descriptions::DistanceValue(100),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn object_dimension_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to meters
        let test = cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue(10);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_meters());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue(25);
        assert_float_eq::assert_float_absolute_eq!(2.5, test.as_meters());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue::unavailable();
        assert_eq!(256, test.0);
        assert!(test.is_unavailable());

        // from meters to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue(10),
            cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue::from_meters(1.).unwrap()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue(25),
            cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue::from_meters(2.5).unwrap()
        );

        assert!(cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue::from_meters(25.4).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue::from_meters(25.5).is_err());

        // out of range value
        let test = cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue::out_of_range();
        assert_eq!(255, test.0);
        assert!(test.is_out_of_range());
        assert!(!test.is_unavailable());
        assert_eq!(ValueRange::OutOfRange, test.as_meters_range());
        assert_eq!(
            test,
            cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue::from_meters_range(ValueRange::Value(
                30.
            ))
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue(10),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn vehicle_width_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to meters
        let test = cdd_2_2_1::etsi_its_cdd::VehicleWidth(10);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_meters());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::VehicleWidth(25);
        assert_float_eq::assert_float_absolute_eq!(2.5, test.as_meters());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::VehicleWidth::unavailable();
        assert_eq!(62, test.0);
        assert!(test.is_unavailable());

        // from meters to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleWidth(10),
            cdd_2_2_1::etsi_its_cdd::VehicleWidth::from_meters(1.).unwrap()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleWidth(25),
            cdd_2_2_1::etsi_its_cdd::VehicleWidth::from_meters(2.5).unwrap()
        );

        assert!(cdd_2_2_1::etsi_its_cdd::VehicleWidth::from_meters(6.0).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::VehicleWidth::from_meters(6.1).is_err());
        assert!(!cdd_2_2_1::etsi_its_cdd::VehicleWidth::is_meters_out_of_range(6.0));
        assert!(cdd_2_2_1::etsi_its_cdd::VehicleWidth::is_meters_out_of_range(6.1));

        // out of range value
        let test = cdd_2_2_1::etsi_its_cdd::VehicleWidth::out_of_range();
        assert_eq!(61, test.0);
        assert!(test.is_out_of_range());
        assert!(!test.is_unavailable());
        assert_eq!(None, test.try_as_meters());
        assert_eq!(ValueRange::OutOfRange, test.as_meters_range());

        // ValueRange conversions
        assert_eq!(
            ValueRange::Value(2.5),
            cdd_2_2_1::etsi_its_cdd::VehicleWidth(25).as_meters_range()
        );
        assert_eq!(
            ValueRange::Unavailable,
            cdd_2_2_1::etsi_its_cdd::VehicleWidth(62).as_meters_range()
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleWidth(25),
            cdd_2_2_1::etsi_its_cdd::VehicleWidth::from_meters_range(ValueRange::Value(2.5))
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleWidth::out_of_range(),
            cdd_2_2_1::etsi_its_cdd::VehicleWidth::from_meters_range(ValueRange::Value(7.))
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleWidth::out_of_range(),
            ValueRange::OutOfRange.into()
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleWidth::unavailable(),
            ValueRange::Unavailable.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleWidth(10),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn vehicle_length_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to meters
        let test = cdd_2_2_1::etsi_its_cdd::VehicleLengthValue(10);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_meters());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::VehicleLengthValue(25);
        assert_float_eq::assert_float_absolute_eq!(2.5, test.as_meters());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::VehicleLengthValue::unavailable();
        assert_eq!(1023, test.0);
        assert!(test.is_unavailable());

        // from meters to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleLengthValue(10),
            cdd_2_2_1::etsi_its_cdd::VehicleLengthValue::from_meters(1.).unwrap()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleLengthValue(25),
            cdd_2_2_1::etsi_its_cdd::VehicleLengthValue::from_meters(2.5).unwrap()
        );

        assert!(cdd_2_2_1::etsi_its_cdd::VehicleLengthValue::from_meters(102.1).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::VehicleLengthValue::from_meters(102.2).is_err());

        // out of range value
        let test = cdd_2_2_1::etsi_its_cdd::VehicleLengthValue::out_of_range();
        assert_eq!(1022, test.0);
        assert!(test.is_out_of_range());
        assert_eq!(ValueRange::OutOfRange, test.as_meters_range());
        assert_eq!(
            test,
            cdd_2_2_1::etsi_its_cdd::VehicleLengthValue::from_meters_range(ValueRange::Value(150.))
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VehicleLengthValue(10),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn delta_altitude_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to meters
        let test = cdd_2_2_1::etsi_its_cdd::DeltaAltitude(100);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_meters());
        assert!(!test.is_unavailable());
        assert_eq!(
            ExtendedValueRange::Value(1.),
            test.as_extended_meters_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::DeltaAltitude(-250);
        assert_float_eq::assert_float_absolute_eq!(-2.5, test.as_meters());

        // special values
        let test = cdd_2_2_1::etsi_its_cdd::DeltaAltitude::unavailable();
        assert_eq!(12800, test.0);
        assert!(test.is_unavailable());
        assert_eq!(None, test.try_as_meters());
        assert_eq!(
            ExtendedValueRange::Unavailable,
            test.as_extended_meters_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::DeltaAltitude::negative_out_of_range();
        assert_eq!(-12700, test.0);
        assert!(test.is_negative_out_of_range());
        assert!(!test.is_positive_out_of_range());
        assert_eq!(None, test.try_as_meters());
        assert_eq!(
            ExtendedValueRange::NegativeOutOfRange,
            test.as_extended_meters_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::DeltaAltitude::positive_out_of_range();
        assert_eq!(12799, test.0);
        assert!(test.is_positive_out_of_range());
        assert!(!test.is_negative_out_of_range());
        assert_eq!(
            ExtendedValueRange::PositiveOutOfRange,
            test.as_extended_meters_range()
        );

        // from meters to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude(100),
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude::from_meters(1.).unwrap()
        );
        assert!(cdd_2_2_1::etsi_its_cdd::DeltaAltitude::from_meters(127.98).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::DeltaAltitude::from_meters(127.99).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::DeltaAltitude::from_meters(-126.99).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::DeltaAltitude::from_meters(-127.).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::DeltaAltitude::is_meters_out_of_range(200.));
        assert!(!cdd_2_2_1::etsi_its_cdd::DeltaAltitude::is_meters_out_of_range(1.));

        // ExtendedValueRange to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude(100),
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude::from_extended_meters_range(
                ExtendedValueRange::Value(1.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude::positive_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude::from_extended_meters_range(
                ExtendedValueRange::Value(200.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude::negative_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude::from_extended_meters_range(
                ExtendedValueRange::Value(-200.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude::unavailable(),
            ExtendedValueRange::Unavailable.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::DeltaAltitude(100),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn speed_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to m/s
        let test = cdd_2_2_1::etsi_its_cdd::SpeedValue(100);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_mps());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::SpeedValue(1);
        assert_float_eq::assert_float_absolute_eq!(0.01, test.as_mps());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::SpeedValue::unavailable();
        assert_eq!(16_383, test.0);
        assert!(test.is_unavailable());

        // from m/s to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SpeedValue(100),
            cdd_2_2_1::etsi_its_cdd::SpeedValue::from_mps(1.).unwrap()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SpeedValue(1),
            cdd_2_2_1::etsi_its_cdd::SpeedValue::from_mps(0.01).unwrap()
        );

        assert!(cdd_2_2_1::etsi_its_cdd::SpeedValue::from_mps(163.81).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::SpeedValue::from_mps(163.82).is_err());

        // out of range value
        let test = cdd_2_2_1::etsi_its_cdd::SpeedValue::out_of_range();
        assert_eq!(16_382, test.0);
        assert!(test.is_out_of_range());
        assert!(!test.is_unavailable());
        assert_eq!(None, test.try_as_mps());
        assert_eq!(None, test.try_as_kmh());
        assert_eq!(ValueRange::OutOfRange, test.as_mps_range());
        assert_eq!(ValueRange::OutOfRange, test.as_kmh_range());

        // ValueRange conversions in m/s and km/h
        assert_eq!(
            ValueRange::Value(1.),
            cdd_2_2_1::etsi_its_cdd::SpeedValue(100).as_mps_range()
        );
        assert_eq!(
            ValueRange::Unavailable,
            cdd_2_2_1::etsi_its_cdd::SpeedValue(16_383).as_kmh_range()
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SpeedValue(100),
            cdd_2_2_1::etsi_its_cdd::SpeedValue::from_kmh_range(ValueRange::Value(3.6))
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SpeedValue::out_of_range(),
            cdd_2_2_1::etsi_its_cdd::SpeedValue::from_mps_range(ValueRange::Value(200.))
        );
        // 163.83 m/s converts to 16383, which must not be mistaken for "unavailable"
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SpeedValue::out_of_range(),
            cdd_2_2_1::etsi_its_cdd::SpeedValue::from_mps_range(ValueRange::Value(163.83))
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SpeedValue::out_of_range(),
            cdd_2_2_1::etsi_its_cdd::SpeedValue::from_kmh_range(ValueRange::Value(1000.))
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SpeedValue::unavailable(),
            ValueRange::Unavailable.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SpeedValue(100),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn velocity_component_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to m/s and km/h
        let test = cdd_2_2_1::etsi_its_cdd::VelocityComponentValue(100);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_mps());
        assert_float_eq::assert_float_absolute_eq!(3.6, test.as_kmh());
        assert!(!test.is_unavailable());
        assert_eq!(ExtendedValueRange::Value(1.), test.as_extended_mps_range());

        let test = cdd_2_2_1::etsi_its_cdd::VelocityComponentValue(-100);
        assert_float_eq::assert_float_absolute_eq!(-1., test.as_mps());

        // special values
        let test = cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::unavailable();
        assert_eq!(16_383, test.0);
        assert!(test.is_unavailable());
        assert_eq!(
            ExtendedValueRange::Unavailable,
            test.as_extended_mps_range()
        );
        assert_eq!(
            ExtendedValueRange::Unavailable,
            test.as_extended_kmh_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::negative_out_of_range();
        assert_eq!(-16_383, test.0);
        assert!(test.is_negative_out_of_range());
        assert_eq!(None, test.try_as_mps());
        assert_eq!(None, test.try_as_kmh());
        assert_eq!(
            ExtendedValueRange::NegativeOutOfRange,
            test.as_extended_kmh_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::positive_out_of_range();
        assert_eq!(16_382, test.0);
        assert!(test.is_positive_out_of_range());
        assert_eq!(
            ExtendedValueRange::PositiveOutOfRange,
            test.as_extended_mps_range()
        );

        // from m/s and km/h to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue(100),
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::from_mps(1.).unwrap()
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue(100),
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::from_kmh(3.6).unwrap()
        );
        assert!(cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::from_mps(163.81).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::from_mps(163.82).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::from_mps(-163.82).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::from_mps(-163.83).is_err());

        // ExtendedValueRange to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue(100),
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::from_extended_kmh_range(
                ExtendedValueRange::Value(3.6)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::positive_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::from_extended_mps_range(
                ExtendedValueRange::Value(200.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::negative_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::from_extended_kmh_range(
                ExtendedValueRange::Value(-1000.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue::unavailable(),
            ExtendedValueRange::Unavailable.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::VelocityComponentValue(100),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_dsrc_2_2_1")]
    fn velocity_test() {
        use c_its_parser::standards::dsrc_2_2_1;

        // from ETSI to m/s and km/h
        let test = dsrc_2_2_1::etsi_its_dsrc::Velocity(50);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_mps());
        assert_float_eq::assert_float_absolute_eq!(3.6, test.as_kmh());
        assert_eq!(Some(1.), test.try_as_mps());
        assert!(!test.is_unavailable());

        let test = dsrc_2_2_1::etsi_its_dsrc::Velocity(1);
        assert_float_eq::assert_float_absolute_eq!(0.02, test.as_mps());

        // unavailable value
        let test = dsrc_2_2_1::etsi_its_dsrc::Velocity::unavailable();
        assert_eq!(8191, test.0);
        assert!(test.is_unavailable());
        assert_eq!(None, test.try_as_mps());
        assert_eq!(None, test.try_as_kmh());

        // from m/s and km/h to ETSI
        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::Velocity(50),
            dsrc_2_2_1::etsi_its_dsrc::Velocity::from_mps(1.).unwrap()
        );
        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::Velocity(50),
            dsrc_2_2_1::etsi_its_dsrc::Velocity::from_kmh(3.6).unwrap()
        );
        assert!(dsrc_2_2_1::etsi_its_dsrc::Velocity::from_mps(163.8).is_ok());
        assert!(dsrc_2_2_1::etsi_its_dsrc::Velocity::from_mps(163.82).is_err());
        assert!(dsrc_2_2_1::etsi_its_dsrc::Velocity::from_mps(200.).is_err());

        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::Velocity(50),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn longitudinal_acceleration_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to m/s/s
        let test = cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue(10);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_mpss());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue(25);
        assert_float_eq::assert_float_absolute_eq!(2.5, test.as_mpss());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::unavailable();
        assert_eq!(161, test.0);
        assert!(test.is_unavailable());

        // from m/s/s to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue(10),
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::from_mpss(1.).unwrap()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue(25),
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::from_mpss(2.5).unwrap()
        );

        assert!(cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::from_mpss(15.9).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::from_mpss(16.0).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::from_mpss(-15.9).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::from_mpss(-16.0).is_err());

        // out of range values
        let test = cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::negative_out_of_range();
        assert_eq!(-160, test.0);
        assert!(test.is_negative_out_of_range());
        assert!(!test.is_positive_out_of_range());
        assert_eq!(None, test.try_as_mpss());
        assert_eq!(
            ExtendedValueRange::NegativeOutOfRange,
            test.as_extended_mpss_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::positive_out_of_range();
        assert_eq!(160, test.0);
        assert!(test.is_positive_out_of_range());
        assert!(!test.is_negative_out_of_range());
        assert_eq!(
            ExtendedValueRange::PositiveOutOfRange,
            test.as_extended_mpss_range()
        );

        // ExtendedValueRange conversions
        assert_eq!(
            ExtendedValueRange::Value(1.),
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue(10).as_extended_mpss_range()
        );
        assert_eq!(
            ExtendedValueRange::Unavailable,
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue(161).as_extended_mpss_range()
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::positive_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::from_extended_mpss_range(
                ExtendedValueRange::Value(20.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::negative_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::from_extended_mpss_range(
                ExtendedValueRange::Value(-20.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue::unavailable(),
            ExtendedValueRange::Unavailable.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue(10),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_1_3_1_1")]
    fn lateral_acceleration_test() {
        use c_its_parser::standards::cdd_1_3_1_1;

        // from ETSI to m/s/s
        let test = cdd_1_3_1_1::its_container::LateralAccelerationValue(10);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_mpss());
        assert_eq!(Some(1.), test.try_as_mpss());
        assert!(!test.is_unavailable());

        let test = cdd_1_3_1_1::its_container::LateralAccelerationValue(-25);
        assert_float_eq::assert_float_absolute_eq!(-2.5, test.as_mpss());

        // unavailable value
        let test = cdd_1_3_1_1::its_container::LateralAccelerationValue::unavailable();
        assert_eq!(161, test.0);
        assert!(test.is_unavailable());
        assert_eq!(None, test.try_as_mpss());

        assert_eq!(
            cdd_1_3_1_1::its_container::LateralAccelerationValue(10),
            cdd_1_3_1_1::its_container::LateralAccelerationValue::from_mpss(1.).unwrap()
        );
        assert!(cdd_1_3_1_1::its_container::LateralAccelerationValue::from_mpss(16.0).is_ok());
        assert!(cdd_1_3_1_1::its_container::LateralAccelerationValue::from_mpss(16.1).is_err());
        assert!(cdd_1_3_1_1::its_container::LateralAccelerationValue::from_mpss(-16.0).is_ok());
        assert!(cdd_1_3_1_1::its_container::LateralAccelerationValue::from_mpss(-16.1).is_err());

        assert_eq!(
            cdd_1_3_1_1::its_container::LateralAccelerationValue(10),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn acceleration_magnitude_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to m/s/s
        let test = cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue(10);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_mpss());
        assert!(!test.is_unavailable());
        assert!(!test.is_out_of_range());
        assert_eq!(ValueRange::Value(1.), test.as_mpss_range());

        // special values
        let test = cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue::unavailable();
        assert_eq!(161, test.0);
        assert!(test.is_unavailable());
        assert_eq!(None, test.try_as_mpss());
        assert_eq!(ValueRange::Unavailable, test.as_mpss_range());

        let test = cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue::out_of_range();
        assert_eq!(160, test.0);
        assert!(test.is_out_of_range());
        assert_eq!(None, test.try_as_mpss());
        assert_eq!(ValueRange::OutOfRange, test.as_mpss_range());

        // from m/s/s to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue(25),
            cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue::from_mpss(2.5).unwrap()
        );
        assert!(cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue::from_mpss(15.9).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue::from_mpss(16.0).is_err());

        // ValueRange to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue(25),
            cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue::from_mpss_range(
                ValueRange::Value(2.5)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue::out_of_range(),
            cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue::from_mpss_range(
                ValueRange::Value(30.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue::out_of_range(),
            ValueRange::OutOfRange.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue(10),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn curvature_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // raw values
        let test = cdd_2_2_1::etsi_its_cdd::CurvatureValue(-500);
        assert_eq!(Some(-500), test.try_as_raw());
        assert_eq!(
            ExtendedValueRange::Value(-500),
            test.as_extended_raw_range()
        );

        // special values
        let test = cdd_2_2_1::etsi_its_cdd::CurvatureValue::unavailable();
        assert_eq!(1023, test.0);
        assert!(test.is_unavailable());
        assert_eq!(
            ExtendedValueRange::Unavailable,
            test.as_extended_raw_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::CurvatureValue::negative_out_of_range();
        assert_eq!(-1023, test.0);
        assert!(test.is_negative_out_of_range());
        assert_eq!(None, test.try_as_raw());
        assert_eq!(
            ExtendedValueRange::NegativeOutOfRange,
            test.as_extended_raw_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::CurvatureValue::positive_out_of_range();
        assert_eq!(1022, test.0);
        assert!(test.is_positive_out_of_range());
        assert_eq!(
            ExtendedValueRange::PositiveOutOfRange,
            test.as_extended_raw_range()
        );

        // raw value to ETSI
        assert!(cdd_2_2_1::etsi_its_cdd::CurvatureValue::from_raw(-1022).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::CurvatureValue::from_raw(-1023).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::CurvatureValue::from_raw(1021).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::CurvatureValue::from_raw(1022).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::CurvatureValue::from_raw(1023).is_err());

        // ExtendedValueRange to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::CurvatureValue::positive_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::CurvatureValue::from_extended_raw_range(
                ExtendedValueRange::Value(2000)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::CurvatureValue::negative_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::CurvatureValue::from_extended_raw_range(
                ExtendedValueRange::Value(-2000)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::CurvatureValue::unavailable(),
            ExtendedValueRange::Unavailable.into()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn confidence_level_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // raw values
        let test = cdd_2_2_1::etsi_its_cdd::ConfidenceLevel(95);
        assert_eq!(Some(95), test.try_as_raw());
        assert_eq!(95_u8, u8::from(&test));
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::ConfidenceLevel::unavailable();
        assert_eq!(101, test.0);
        assert!(test.is_unavailable());
        assert_eq!(None, test.try_as_raw());

        // raw value to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::ConfidenceLevel(100),
            cdd_2_2_1::etsi_its_cdd::ConfidenceLevel::from_raw(100).unwrap()
        );
        assert!(cdd_2_2_1::etsi_its_cdd::ConfidenceLevel::from_raw(101).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::ConfidenceLevel::from_raw(0).is_err());

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::ConfidenceLevel(95),
            95_u8.try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn number_of_occupants_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // raw values
        let test = cdd_2_2_1::etsi_its_cdd::NumberOfOccupants(5);
        assert_eq!(Some(5), test.try_as_raw());
        assert_eq!(ValueRange::Value(5), test.as_raw_range());
        assert_eq!(5_u8, u8::from(test));

        // special values
        let test = cdd_2_2_1::etsi_its_cdd::NumberOfOccupants::unavailable();
        assert_eq!(127, test.0);
        assert!(test.is_unavailable());
        assert_eq!(None, test.try_as_raw());
        assert_eq!(ValueRange::Unavailable, test.as_raw_range());

        let test = cdd_2_2_1::etsi_its_cdd::NumberOfOccupants::out_of_range();
        assert_eq!(126, test.0);
        assert!(test.is_out_of_range());
        assert_eq!(None, test.try_as_raw());
        assert_eq!(ValueRange::OutOfRange, test.as_raw_range());

        // raw value to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::NumberOfOccupants(125),
            cdd_2_2_1::etsi_its_cdd::NumberOfOccupants::from_raw(125).unwrap()
        );
        assert!(cdd_2_2_1::etsi_its_cdd::NumberOfOccupants::from_raw(126).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::NumberOfOccupants::from_raw(127).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::NumberOfOccupants::from_raw(200).is_err());

        // ValueRange to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::NumberOfOccupants::out_of_range(),
            cdd_2_2_1::etsi_its_cdd::NumberOfOccupants::from_raw_range(ValueRange::Value(200))
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::NumberOfOccupants::unavailable(),
            ValueRange::Unavailable.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::NumberOfOccupants(5),
            5_u8.try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn cartesian_angle_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to degrees
        let test = cdd_2_2_1::etsi_its_cdd::CartesianAngleValue(10);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_deg());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::CartesianAngleValue(25);
        assert_float_eq::assert_float_absolute_eq!(2.5, test.as_deg());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::CartesianAngleValue::unavailable();
        assert_eq!(3601, test.0);
        assert!(test.is_unavailable());

        // from degrees to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::CartesianAngleValue(10),
            cdd_2_2_1::etsi_its_cdd::CartesianAngleValue::from_deg(1.).unwrap()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::CartesianAngleValue(25),
            cdd_2_2_1::etsi_its_cdd::CartesianAngleValue::from_deg(2.5).unwrap()
        );

        assert!(cdd_2_2_1::etsi_its_cdd::CartesianAngleValue::from_deg(360.0).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::CartesianAngleValue::from_deg(360.1).is_err());

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::CartesianAngleValue(10),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_dsrc_2_2_1")]
    fn dsrc_angle_test() {
        use c_its_parser::standards::dsrc_2_2_1;

        // from ETSI to degrees
        let test = dsrc_2_2_1::etsi_its_dsrc::Angle(80);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_deg());
        assert!(!test.is_unavailable());

        let test = dsrc_2_2_1::etsi_its_dsrc::Angle(1);
        assert_float_eq::assert_float_absolute_eq!(0.0125, test.as_deg());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = dsrc_2_2_1::etsi_its_dsrc::Angle::unavailable();
        assert_eq!(28800, test.0);
        assert!(test.is_unavailable());

        // from degrees to ETSI
        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::Angle(80),
            dsrc_2_2_1::etsi_its_dsrc::Angle::from_deg(1.).unwrap()
        );

        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::Angle(1),
            dsrc_2_2_1::etsi_its_dsrc::Angle::from_deg(0.0125).unwrap()
        );

        assert!(dsrc_2_2_1::etsi_its_dsrc::Angle::from_deg(359.9875).is_ok());
        assert!(dsrc_2_2_1::etsi_its_dsrc::Angle::from_deg(28801. / 80.).is_err());

        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::Angle(80),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn heading_confidence_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to degrees
        let test = cdd_2_2_1::etsi_its_cdd::HeadingConfidence(10);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_deg());
        assert_eq!(ValueRange::Value(1.), test.as_deg_range());

        // special values
        let test = cdd_2_2_1::etsi_its_cdd::HeadingConfidence::unavailable();
        assert_eq!(127, test.0);
        assert!(test.is_unavailable());
        assert_eq!(ValueRange::Unavailable, test.as_deg_range());

        let test = cdd_2_2_1::etsi_its_cdd::HeadingConfidence::out_of_range();
        assert_eq!(126, test.0);
        assert!(test.is_out_of_range());
        assert_eq!(None, test.try_as_deg());
        assert_eq!(ValueRange::OutOfRange, test.as_deg_range());

        // from degrees to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::HeadingConfidence(125),
            cdd_2_2_1::etsi_its_cdd::HeadingConfidence::from_deg(12.5).unwrap()
        );
        assert!(cdd_2_2_1::etsi_its_cdd::HeadingConfidence::from_deg(12.6).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::HeadingConfidence::from_deg(0.).is_err());

        // ValueRange to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::HeadingConfidence::out_of_range(),
            cdd_2_2_1::etsi_its_cdd::HeadingConfidence::from_deg_range(ValueRange::Value(20.))
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::HeadingConfidence::unavailable(),
            ValueRange::Unavailable.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::HeadingConfidence(10),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn steering_wheel_angle_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to degrees
        let test = cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue(510);
        assert_float_eq::assert_float_absolute_eq!(765., test.as_deg());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue(1);
        assert_float_eq::assert_float_absolute_eq!(1.5, test.as_deg());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::unavailable();
        assert_eq!(512, test.0);
        assert!(test.is_unavailable());

        // from degrees to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue(510),
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::from_deg(765.).unwrap()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue(1),
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::from_deg(1.5).unwrap()
        );

        assert!(cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::from_deg(510. * 1.5).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::from_deg(511. * 1.5).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::from_deg(-510. * 1.5).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::from_deg(-511. * 1.5).is_err());

        // out of range values
        let test = cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::negative_out_of_range();
        assert_eq!(-511, test.0);
        assert!(test.is_negative_out_of_range());
        assert_eq!(None, test.try_as_deg());
        assert_eq!(
            ExtendedValueRange::NegativeOutOfRange,
            test.as_extended_deg_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::positive_out_of_range();
        assert_eq!(511, test.0);
        assert!(test.is_positive_out_of_range());
        assert_eq!(
            ExtendedValueRange::PositiveOutOfRange,
            test.as_extended_deg_range()
        );

        // ExtendedValueRange conversions
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::positive_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::from_extended_deg_range(
                ExtendedValueRange::Value(1000.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::negative_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::from_extended_deg_range(
                ExtendedValueRange::Value(-1000.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue::unavailable(),
            ExtendedValueRange::Unavailable.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue(510),
            (765.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn yaw_rate_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to deg/s
        let test = cdd_2_2_1::etsi_its_cdd::YawRateValue(100);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_deg_rate());
        assert!(!test.is_unavailable());

        let test = cdd_2_2_1::etsi_its_cdd::YawRateValue(1);
        assert_float_eq::assert_float_absolute_eq!(0.01, test.as_deg_rate());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_2_2_1::etsi_its_cdd::YawRateValue::unavailable();
        assert_eq!(32767, test.0);
        assert!(test.is_unavailable());

        // from deg/s to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::YawRateValue(100),
            cdd_2_2_1::etsi_its_cdd::YawRateValue::from_deg_rate(1.).unwrap()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::YawRateValue(1),
            cdd_2_2_1::etsi_its_cdd::YawRateValue::from_deg_rate(0.01).unwrap()
        );

        assert!(cdd_2_2_1::etsi_its_cdd::YawRateValue::from_deg_rate(327.65).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::YawRateValue::from_deg_rate(327.66).is_err());
        assert!(cdd_2_2_1::etsi_its_cdd::YawRateValue::from_deg_rate(-327.65).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::YawRateValue::from_deg_rate(-327.66).is_err());

        // out of range values
        let test = cdd_2_2_1::etsi_its_cdd::YawRateValue::negative_out_of_range();
        assert_eq!(-32766, test.0);
        assert!(test.is_negative_out_of_range());
        assert_eq!(None, test.try_as_deg_rate());
        assert_eq!(
            ExtendedValueRange::NegativeOutOfRange,
            test.as_extended_deg_rate_range()
        );

        let test = cdd_2_2_1::etsi_its_cdd::YawRateValue::positive_out_of_range();
        assert_eq!(32766, test.0);
        assert!(test.is_positive_out_of_range());
        assert_eq!(
            ExtendedValueRange::PositiveOutOfRange,
            test.as_extended_deg_rate_range()
        );

        // ExtendedValueRange conversions
        assert_eq!(
            ExtendedValueRange::Unavailable,
            cdd_2_2_1::etsi_its_cdd::YawRateValue(32767).as_extended_deg_rate_range()
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::YawRateValue::positive_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::YawRateValue::from_extended_deg_rate_range(
                ExtendedValueRange::Value(500.)
            )
        );
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::YawRateValue::negative_out_of_range(),
            cdd_2_2_1::etsi_its_cdd::YawRateValue::from_extended_deg_rate_range(
                ExtendedValueRange::Value(-500.)
            )
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::YawRateValue(100),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_cdd_1_3_1_1")]
    fn yaw_rate_cdd_1_3_1_1_test() {
        use c_its_parser::standards::cdd_1_3_1_1;

        // from ETSI to deg/s
        let test = cdd_1_3_1_1::its_container::YawRateValue(100);
        assert_float_eq::assert_float_absolute_eq!(1., test.as_deg_rate());
        assert_eq!(Some(1.), test.try_as_deg_rate());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = cdd_1_3_1_1::its_container::YawRateValue::unavailable();
        assert_eq!(32767, test.0);
        assert!(test.is_unavailable());
        assert_eq!(None, test.try_as_deg_rate());

        assert_eq!(
            cdd_1_3_1_1::its_container::YawRateValue(100),
            cdd_1_3_1_1::its_container::YawRateValue::from_deg_rate(1.).unwrap()
        );
        assert!(cdd_1_3_1_1::its_container::YawRateValue::from_deg_rate(327.66).is_ok());
        assert!(cdd_1_3_1_1::its_container::YawRateValue::from_deg_rate(327.67).is_err());
        assert!(cdd_1_3_1_1::its_container::YawRateValue::from_deg_rate(-327.66).is_ok());
        assert!(cdd_1_3_1_1::its_container::YawRateValue::from_deg_rate(-327.67).is_err());

        assert_eq!(
            cdd_1_3_1_1::its_container::YawRateValue(100),
            (1.).try_into().unwrap()
        );
    }

    #[test]
    #[cfg(feature = "_dsrc_2_2_1")]
    fn dsecond_test() {
        use c_its_parser::standards::dsrc_2_2_1;

        // from ETSI to seconds
        let test = dsrc_2_2_1::etsi_its_dsrc::DSecond(1000);
        assert_eq!(1000, test.as_millis());
        assert!(!test.is_unavailable());

        let test = dsrc_2_2_1::etsi_its_dsrc::DSecond(1);
        assert_eq!(1, test.as_millis());
        assert!(!test.is_unavailable());

        // unavailable value
        let test = dsrc_2_2_1::etsi_its_dsrc::DSecond::unavailable();
        assert_eq!(65535, test.0);
        assert!(test.is_unavailable());

        // from seconds to ETSI
        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::DSecond(1000),
            dsrc_2_2_1::etsi_its_dsrc::DSecond::from_millis(1000).unwrap()
        );

        assert_eq!(
            dsrc_2_2_1::etsi_its_dsrc::DSecond(1),
            dsrc_2_2_1::etsi_its_dsrc::DSecond::from_millis(1).unwrap()
        );

        assert!(dsrc_2_2_1::etsi_its_dsrc::DSecond::from_millis(60999).is_ok());
        assert!(dsrc_2_2_1::etsi_its_dsrc::DSecond::from_millis(61000).is_err());
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn path_delta_time_test() {
        use c_its_parser::standards::cdd_2_2_1;

        // from ETSI to millis
        let test = cdd_2_2_1::etsi_its_cdd::PathDeltaTime(100.into());
        assert_eq!(1000, test.as_millis());
        let test = cdd_2_2_1::etsi_its_cdd::PathDeltaTime(1.into());
        assert_eq!(10, test.as_millis());

        // from millis to ETSI
        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::PathDeltaTime(100.into()),
            cdd_2_2_1::etsi_its_cdd::PathDeltaTime::from_millis(1000).unwrap()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::PathDeltaTime(1.into()),
            cdd_2_2_1::etsi_its_cdd::PathDeltaTime::from_millis(10).unwrap()
        );

        assert!(cdd_2_2_1::etsi_its_cdd::PathDeltaTime::from_millis(655_350).is_ok());
        assert!(cdd_2_2_1::etsi_its_cdd::PathDeltaTime::from_millis(655_360).is_err());
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn cause_code_choice_test() {
        use c_its_parser::standards::cdd_2_2_1::etsi_its_cdd::CauseCodeChoice;
        use c_its_parser::standards::extensions::its_scc;

        // build a CC 3/3
        let ref_tuple = (3, 3);
        let ref_ccc =
            CauseCodeChoice::roadworks3(its_scc::Roadworks::SlowMovingRoadMaintenance.into());

        let test = CauseCodeChoice::try_from_u8_tuple(ref_tuple.0, ref_tuple.1).unwrap();
        assert_eq!(ref_ccc, test);
        assert_eq!(ref_tuple, test.to_u8_tuple());

        // build a CC 95/1
        let ref_tuple = (95, 1);
        let ref_ccc = CauseCodeChoice::emergencyVehicleApproaching95(
            its_scc::EmergencyVehicleApproaching::EmergencyVehicleApproaching.into(),
        );

        let test = CauseCodeChoice::try_from_u8_tuple(ref_tuple.0, ref_tuple.1).unwrap();
        assert_eq!(ref_ccc, test);
        assert_eq!(ref_tuple, test.to_u8_tuple());
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn scc_test() {
        use c_its_parser::standards::cdd_2_2_1::etsi_its_cdd;

        // build a roadworks SCC
        assert_eq!(
            etsi_its_cdd::RoadworksSubCauseCode(3),
            etsi_its_cdd::RoadworksSubCauseCode::from(3)
        );

        // build a roadworks SCC
        assert_eq!(
            etsi_its_cdd::EmergencyVehicleApproachingSubCauseCode(1),
            etsi_its_cdd::EmergencyVehicleApproachingSubCauseCode::from(1)
        );
    }

    #[test]
    #[cfg(feature = "_cdd_2_2_1")]
    fn cause_code_ext_test() {
        use c_its_parser::standards::cdd_2_2_1;
        use c_its_parser::standards::extensions::its_scc;

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::RoadworksSubCauseCode(0),
            its_scc::Roadworks::Unavailable.into()
        );

        assert_eq!(
            cdd_2_2_1::etsi_its_cdd::RoadworksSubCauseCode(3),
            its_scc::Roadworks::SlowMovingRoadMaintenance.into()
        );
    }
}
