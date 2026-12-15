// Copyright (c) 2025 consider it GmbH

//! Conversions between ETSI ASN.1 values and common (SI) units
//!
//! Take a look at the individual data types in [`crate::standards`] to discover available conversion methods and initialization functions.

pub const MPS_TO_KMH_FACTOR: f32 = 3.6;

#[cfg(feature = "_cdd_1_3_1_1")]
use crate::standards::cdd_1_3_1_1;
#[cfg(feature = "_cdd_2_2_1")]
use crate::standards::cdd_2_2_1;
#[cfg(feature = "cpm_1")]
use crate::standards::cpm_1;
#[cfg(feature = "_dsrc_2_2_1")]
use crate::standards::dsrc_2_2_1;

/// Enum representation for ETSI types which have a range and a special "outofrange" and "unavailable" value
#[cfg(any(
    feature = "_cdd_1_3_1_1",
    feature = "_cdd_2_2_1",
    feature = "_dsrc_2_2_1",
    feature = "cpm_1"
))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValueRange<T = f32> {
    Value(T),
    OutOfRange,
    Unavailable,
}

/// Enum representation for ETSI types which have a range and a special "negative outofrange", "positive outofrange" and "unavailable" value
#[cfg(any(
    feature = "_cdd_1_3_1_1",
    feature = "_cdd_2_2_1",
    feature = "_dsrc_2_2_1",
    feature = "cpm_1"
))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExtendedValueRange<T = f32> {
    Value(T),
    NegativeOutOfRange,
    PositiveOutOfRange,
    Unavailable,
}

/// Create conversions for ETSI type `t` and some "unavailable" value
#[cfg(any(feature = "_cdd_1_3_1_1", feature = "_cdd_2_2_1"))]
macro_rules! latlon_to_deg {
    ($t:ty, $unavailable:expr) => {
        impl $t {
            /// convert ETSI Latitude/ Longitude to degrees
            #[must_use]
            pub fn as_deg(&self) -> f64 {
                f64::from(self.0) / 10_000_000.
            }

            /// convert ETSI Latitude/ Longitude to degrees or `None` if "unavailable"
            #[must_use]
            pub fn try_as_deg(&self) -> Option<f64> {
                if self.is_unavailable() {
                    None
                } else {
                    Some(self.as_deg())
                }
            }

            /// convert ETSI Latitude/ Longitude to degrees
            #[must_use]
            pub fn from_deg(other: f64) -> Self {
                Self((other * 10_000_000.) as i32)
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }
        }
    };
}

#[cfg(feature = "_cdd_1_3_1_1")]
latlon_to_deg!(cdd_1_3_1_1::its_container::Longitude, 1_800_000_001);
#[cfg(feature = "_cdd_1_3_1_1")]
latlon_to_deg!(cdd_1_3_1_1::its_container::Latitude, 900_000_001);
#[cfg(feature = "_cdd_2_2_1")]
latlon_to_deg!(cdd_2_2_1::etsi_its_cdd::Longitude, 1_800_000_001);
#[cfg(feature = "_cdd_2_2_1")]
latlon_to_deg!(cdd_2_2_1::etsi_its_cdd::Latitude, 900_000_001);

#[cfg(feature = "_cdd_1_3_1_1")]
latlon_to_deg!(cdd_1_3_1_1::its_container::DeltaLongitude, 131_072);
#[cfg(feature = "_cdd_1_3_1_1")]
latlon_to_deg!(cdd_1_3_1_1::its_container::DeltaLatitude, 131_072);
#[cfg(feature = "_cdd_2_2_1")]
latlon_to_deg!(cdd_2_2_1::etsi_its_cdd::DeltaLongitude, 131_072);
#[cfg(feature = "_cdd_2_2_1")]
latlon_to_deg!(cdd_2_2_1::etsi_its_cdd::DeltaLatitude, 131_072);

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv`
#[cfg(feature = "cpm_1")]
macro_rules! etsi_to_meters {
    ($t:ty, $tt:ty, $conv:expr) => {
        impl $t {
            /// convert ETSI data to meters
            #[must_use]
            pub fn as_meters(&self) -> f32 {
                self.0 as f32 / $conv
            }

            /// create ETSI data from meters
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_meters(value: f32) -> Result<Self, alloc::string::String> {
                use rasn::AsnType;

                #[allow(clippy::cast_possible_truncation)]
                let etsi_val = (value * $conv) as $tt;

                if let Some(constraints) = Self::CONSTRAINTS.value() {
                    if !constraints.constraint.in_bound(&etsi_val) {
                        return Err(alloc::format!("Value out of bounds"));
                    }
                }

                Ok(Self(etsi_val))
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_meters()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_meters()
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_meters(value)
            }
        }
    };
}

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "unavailable" value
#[cfg(any(feature = "_cdd_1_3_1_1", feature = "_dsrc_2_2_1"))]
macro_rules! etsi_to_meters_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI data to meters
            #[must_use]
            pub fn as_meters(&self) -> f32 {
                self.0 as f32 / $conv
            }

            /// convert ETSI data to meters or `None` if "unavailable"
            #[must_use]
            pub fn try_as_meters(&self) -> Option<f32> {
                if self.is_unavailable() {
                    None
                } else {
                    Some(self.as_meters())
                }
            }

            /// create ETSI data from meters
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_meters(value: f32) -> Result<Self, alloc::string::String> {
                use rasn::AsnType;

                #[allow(clippy::cast_possible_truncation)]
                let etsi_val = (value * $conv) as $tt;

                if let Some(constraints) = Self::CONSTRAINTS.value() {
                    if !constraints.constraint.in_bound(&etsi_val) {
                        return Err(alloc::format!("Value out of bounds"));
                    }
                }

                // Not all "unavailable" values are positive, but always at the very edge of the allowed value range.
                // So by checking for constraints first, we can use a strict equals condition.
                if etsi_val == $unavailable {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(Self(etsi_val))
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_meters()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_meters()
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_meters(value)
            }
        }
    };
}

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv`, and some "outofrange" and "unavailable" value
#[cfg(any(
    feature = "_cdd_1_3_1_1",
    feature = "_cdd_2_2_1",
    feature = "cpm_1",
    feature = "_dsrc_2_2_1",
))]
macro_rules! etsi_to_meters_outofrange_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI data to meters
            #[must_use]
            pub fn as_meters(&self) -> f32 {
                self.0 as f32 / $conv
            }

            /// convert ETSI data to meters or `None` if "outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_meters(&self) -> Option<f32> {
                match self.as_meters_range() {
                    ValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI data to `ValueRange` in meters
            #[must_use]
            pub fn as_meters_range(&self) -> ValueRange {
                if self.is_unavailable() {
                    ValueRange::Unavailable
                } else if self.is_out_of_range() {
                    ValueRange::OutOfRange
                } else {
                    ValueRange::Value(self.as_meters())
                }
            }

            /// create ETSI data from meters
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_meters(value: f32) -> Result<Self, alloc::string::String> {
                let converted = Self::from_meters_range(ValueRange::Value(value));

                if converted.is_out_of_range() || converted.is_unavailable() {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI data from `ValueRange` in meters
            pub fn from_meters_range(value: ValueRange) -> Self {
                match value {
                    ValueRange::Value(value) => {
                        #[allow(clippy::cast_possible_truncation)]
                        let etsi_val = Self((value * $conv) as $tt);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_out_of_range() || etsi_val.is_unavailable() {
                            return Self::out_of_range();
                        }

                        etsi_val
                    }
                    ValueRange::OutOfRange => Self::out_of_range(),
                    ValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "outofrange" value
            pub fn out_of_range() -> Self {
                Self($outofrange)
            }

            /// determines if the ETSI value is special "outofrange" value or outside value range
            pub fn is_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $outofrange)
                    || Self::CONSTRAINTS
                        .value()
                        .is_some_and(|constraints| !constraints.constraint.in_bound(&self.0))
            }

            /// determines if the value in meters is outside the valid value range
            pub fn is_meters_out_of_range(value: f32) -> bool {
                let converted = Self((value * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_out_of_range() || converted.is_unavailable()
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_meters()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_meters()
            }
        }

        impl From<ValueRange> for $t {
            fn from(other: ValueRange) -> Self {
                Self::from_meters_range(other)
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(other: f32) -> Result<Self, Self::Error> {
                Self::from_meters(other)
            }
        }
    };
}

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "negative outofrange", "positive outofrange" and "unavailable" value
#[cfg(feature = "_cdd_2_2_1")]
macro_rules! etsi_to_meters_pos_neg_outofrange_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $negative_outofrange:expr, $positive_outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI data to meters
            #[must_use]
            pub fn as_meters(&self) -> f32 {
                self.0 as f32 / $conv
            }

            /// convert ETSI data to meters or `None` if "negative outofrange" or "positive outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_meters(&self) -> Option<f32> {
                match self.as_extended_meters_range() {
                    ExtendedValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI data to `ExtendedValueRange` in meters
            #[must_use]
            pub fn as_extended_meters_range(&self) -> ExtendedValueRange {
                if self.is_unavailable() {
                    ExtendedValueRange::Unavailable
                } else if self.is_negative_out_of_range() {
                    ExtendedValueRange::NegativeOutOfRange
                } else if self.is_positive_out_of_range() {
                    ExtendedValueRange::PositiveOutOfRange
                } else {
                    ExtendedValueRange::Value(self.as_meters())
                }
            }

            /// create ETSI data from meters
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_meters(value: f32) -> Result<Self, alloc::string::String> {
                let converted = Self::from_extended_meters_range(ExtendedValueRange::Value(value));

                if converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
                {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI data from `ExtendedValueRange` in meters
            pub fn from_extended_meters_range(value: ExtendedValueRange) -> Self {
                match value {
                    ExtendedValueRange::Value(value) => {
                        #[allow(clippy::cast_possible_truncation)]
                        let etsi_val = Self((value * $conv) as $tt);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_unavailable() {
                            return if $unavailable > $positive_outofrange {
                                Self::positive_out_of_range()
                            } else {
                                Self::negative_out_of_range()
                            };
                        }

                        if etsi_val.is_negative_out_of_range() {
                            return Self::negative_out_of_range();
                        }

                        if etsi_val.is_positive_out_of_range() {
                            return Self::positive_out_of_range();
                        }

                        etsi_val
                    }
                    ExtendedValueRange::NegativeOutOfRange => Self::negative_out_of_range(),
                    ExtendedValueRange::PositiveOutOfRange => Self::positive_out_of_range(),
                    ExtendedValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// determines if the value in meters is outside the valid value range
            pub fn is_meters_out_of_range(value: f32) -> bool {
                let converted = Self((value * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
            }

            /// create ETSI type with "negative_outofrange" value
            pub fn negative_out_of_range() -> Self {
                Self($negative_outofrange)
            }

            /// determines if the ETSI value is special "negative_outofrange" value, or below value range
            pub fn is_negative_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $negative_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_start()
                            .is_some_and(|&lower_bound| i128::from(self.0) < lower_bound)
                    })
            }

            /// create ETSI type with "positive_outofrange" value
            pub fn positive_out_of_range() -> Self {
                Self($positive_outofrange)
            }

            /// determines if the ETSI value is special "positive_outofrange" value, or above value range
            pub fn is_positive_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $positive_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_end()
                            .is_some_and(|&upper_bound| i128::from(self.0) > upper_bound)
                    })
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_meters()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_meters()
            }
        }

        impl From<ExtendedValueRange> for $t {
            fn from(other: ExtendedValueRange) -> Self {
                Self::from_extended_meters_range(other)
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_meters(value)
            }
        }
    };
}

#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_meters_unavailable!(dsrc_2_2_1::etsi_its_dsrc::OffsetB09, i16, 100., -256);
#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_meters_unavailable!(dsrc_2_2_1::etsi_its_dsrc::OffsetB10, i16, 100., -512);
#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_meters_unavailable!(dsrc_2_2_1::etsi_its_dsrc::OffsetB11, i16, 100., -1024);
#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_meters_unavailable!(dsrc_2_2_1::etsi_its_dsrc::OffsetB12, i16, 100., -2048);
#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_meters_unavailable!(dsrc_2_2_1::etsi_its_dsrc::OffsetB13, i16, 100., -4096);
#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_meters_unavailable!(dsrc_2_2_1::etsi_its_dsrc::OffsetB14, i16, 100., -8192);
#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_meters_unavailable!(dsrc_2_2_1::etsi_its_dsrc::OffsetB16, i16, 100., -32768);

#[cfg(feature = "cpm_1")]
etsi_to_meters!(cpm_1::cpm_pdu_descriptions::DistanceValue, i32, 100.);
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::ObjectDimensionValue,
    u16,
    10.,
    255,
    256
);
#[cfg(feature = "cpm_1")]
etsi_to_meters!(cpm_1::cpm_pdu_descriptions::ObjectDimensionValue, u16, 10.);
#[cfg(feature = "cpm_1")]
etsi_to_meters!(cpm_1::cpm_pdu_descriptions::Radius, u16, 10.);
#[cfg(feature = "cpm_1")]
etsi_to_meters!(cpm_1::cpm_pdu_descriptions::Range, u16, 10.);
#[cfg(feature = "cpm_1")]
etsi_to_meters!(cpm_1::cpm_pdu_descriptions::SemiRangeLength, u16, 10.);

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_outofrange_unavailable!(cdd_1_3_1_1::its_container::VehicleWidth, u8, 10., 61, 62); // Unit: 0,1 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::VehicleWidth, u8, 10., 61, 62); // Unit: 0,1 metre
#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(
    cdd_1_3_1_1::its_container::VehicleLengthValue,
    u16,
    10.,
    1023
); // Unit: 0,1 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::VehicleLengthValue,
    u16,
    10.,
    1022,
    1023
); // Unit: 0,1 metre

#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_meters_unavailable!(dsrc_2_2_1::etsi_its_dsrc::VehicleHeight, u8, 20., 127); // Unit: 0,05 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::VehicleHeight, u8, 20., 126, 127); // Unit: 0,05 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_outofrange_unavailable!(
    cdd_1_3_1_1::its_container::SemiAxisLength,
    u16,
    100.,
    4094,
    4095
); // Unit: 0,01 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::SemiAxisLength,
    u16,
    100.,
    4094,
    4095
); // Unit: 0,01 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(cdd_1_3_1_1::its_container::AltitudeValue, i32, 100., 800001); // Unit: 0,01 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::AltitudeValue,
    i32,
    100.,
    -100000,
    800000,
    800001
); // Unit: 0,01 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(cdd_1_3_1_1::its_container::DeltaAltitude, i16, 100., 12800); // Unit: 0,01 metre v/u
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::DeltaAltitude,
    i16,
    100.,
    -12700,
    12799,
    12800
); // Unit: 0,01 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(cdd_1_3_1_1::its_container::HeightLonCarr, u8, 100., 100); // Unit: 0,01 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::HeightLonCarr, u8, 100., 99, 100); // Unit: 0,01 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(cdd_1_3_1_1::its_container::PosLonCarr, u8, 100., 127); // Unit: 0,01 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::PosLonCarr, u8, 100., 126, 127); // Unit: 0,01 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(cdd_1_3_1_1::its_container::PosFrontAx, u8, 100., 20); // Unit: 0,01 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::PosFrontAx, u8, 100., 19, 20); // Unit: 0,01 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(cdd_1_3_1_1::its_container::PosPillar, u8, 100., 30); // Unit: 0,01 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::PosPillar, u8, 100., 29, 30); // Unit: 0,01 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(cdd_1_3_1_1::its_container::WheelBaseVehicle, u8, 100., 127); // Unit: 0,01 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::WheelBaseVehicle,
    u8,
    100.,
    126,
    127
); // Unit: 0,01 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(cdd_1_3_1_1::its_container::TurningRadius, u8, 2.5, 255); // Unit: 0,4 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::TurningRadius, u8, 2.5, 254, 255); // Unit: 0,4 metre

#[cfg(feature = "_cdd_2_2_1")] // CPM v2
etsi_to_meters_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::CoordinateConfidence,
    u16,
    100.,
    4095,
    4096
); // Unit: 0,01 metre

#[cfg(feature = "cpm_1")]
etsi_to_meters!(
    cpm_1::cpm_pdu_descriptions::LongitudinalLanePositionValue,
    u16,
    10.
); // Unit: 0,1 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::LongitudinalLanePositionValue,
    u16,
    10.,
    32766,
    32767
); // Unit: 0,1 metre

#[cfg(feature = "cpm_1")]
etsi_to_meters_outofrange_unavailable!(
    cpm_1::cpm_pdu_descriptions::LongitudinalLanePositionConfidence,
    u8,
    100.,
    101,
    102
); // Unit: 0.01 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::LongitudinalLanePositionConfidence,
    u16,
    10.,
    1022,
    1023
); // Unit: 0,1 metre

#[cfg(feature = "cpm_1")]
etsi_to_meters_outofrange_unavailable!(
    cpm_1::cpm_pdu_descriptions::DistanceConfidence,
    u8,
    100.,
    101,
    102
); // Unit: 0.01 metre

#[cfg(feature = "cpm_1")]
etsi_to_meters_outofrange_unavailable!(
    cpm_1::cpm_pdu_descriptions::ObjectDimensionConfidence,
    u8,
    100.,
    101,
    102
); // Unit: 0.01 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::ObjectDimensionConfidence,
    u8,
    10.,
    31,
    32
); // Unit: 0,1 metre

#[cfg(feature = "_cdd_2_2_1")] // DENM v2
etsi_to_meters_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::Position1d, i16, 1., 8190, 8191); // Unit: 1 metre

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_meters_unavailable!(cdd_1_3_1_1::its_container::PosCentMass, u8, 10., 63); // Unit: 0,1 metre
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_meters_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::PosCentMass, u8, 10., 62, 63); // Unit: 0,1 metre

#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_meters_outofrange_unavailable!(dsrc_2_2_1::etsi_its_dsrc::ZoneLength, u16, 1., 10000, 0); // Unit: 1 metre

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "unavailable" value
#[cfg(any(feature = "cpm_1", feature = "_cdd_1_3_1_1", feature = "_dsrc_2_2_1"))]
macro_rules! etsi_to_mps_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI speed to m/s
            #[must_use]
            pub fn as_mps(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI speed to m/s or `None` if "unavailable"
            #[must_use]
            pub fn try_as_mps(&self) -> Option<f32> {
                if self.is_unavailable() {
                    None
                } else {
                    Some(self.as_mps())
                }
            }

            /// create ETSI speed from m/s
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_mps(value: f32) -> Result<Self, alloc::string::String> {
                use rasn::AsnType;

                #[allow(clippy::cast_possible_truncation)]
                let etsi_val = (value * $conv) as $tt;

                if let Some(constraints) = Self::CONSTRAINTS.value() {
                    if !constraints.constraint.in_bound(&etsi_val) {
                        return Err(alloc::format!("Value out of bounds"));
                    }
                }

                // Not all "unavailable" values are positive, but always at the very edge of the allowed value range.
                // So by checking for constraints first, we can use a strict equals condition.
                if etsi_val == $unavailable {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(Self(etsi_val))
            }

            /// convert ETSI speed to km/h
            #[must_use]
            pub fn as_kmh(&self) -> f32 {
                self.as_mps() * MPS_TO_KMH_FACTOR
            }

            /// convert ETSI speed to km/h or `None` if "unavailable"
            #[must_use]
            pub fn try_as_kmh(&self) -> Option<f32> {
                if self.is_unavailable() {
                    None
                } else {
                    Some(self.as_kmh())
                }
            }

            /// create ETSI speed from km/h
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_kmh(value: f32) -> Result<Self, alloc::string::String> {
                Self::from_mps(value / MPS_TO_KMH_FACTOR)
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_mps()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_mps()
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_mps(value)
            }
        }
    };
}

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "outofrange" and "unavailable" value
#[cfg(any(
    feature = "_cdd_1_3_1_1",
    feature = "_cdd_2_2_1",
    feature = "_dsrc_2_2_1"
))]
macro_rules! etsi_to_mps_outofrange_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI speed to m/s
            #[must_use]
            pub fn as_mps(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI speed to m/s or `None` if "outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_mps(&self) -> Option<f32> {
                match self.as_mps_range() {
                    ValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI speed to `ValueRange` in m/s
            #[must_use]
            pub fn as_mps_range(&self) -> ValueRange {
                if self.is_unavailable() {
                    ValueRange::Unavailable
                } else if self.is_out_of_range() {
                    ValueRange::OutOfRange
                } else {
                    ValueRange::Value(self.as_mps())
                }
            }

            /// create ETSI speed from m/s
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_mps(value: f32) -> Result<Self, alloc::string::String> {
                let converted = Self::from_mps_range(ValueRange::Value(value));

                if converted.is_out_of_range() || converted.is_unavailable() {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI speed from `ValueRange` in m/s
            pub fn from_mps_range(value: ValueRange) -> Self {
                match value {
                    ValueRange::Value(value) => {
                        #[allow(clippy::cast_possible_truncation)]
                        let etsi_val = Self((value * $conv) as $tt);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_out_of_range() || etsi_val.is_unavailable() {
                            return Self::out_of_range();
                        }

                        etsi_val
                    }
                    ValueRange::OutOfRange => Self::out_of_range(),
                    ValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// convert ETSI speed to km/h
            #[must_use]
            pub fn as_kmh(&self) -> f32 {
                self.as_mps() * MPS_TO_KMH_FACTOR
            }

            /// convert ETSI speed to km/h or `None` if  "outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_kmh(&self) -> Option<f32> {
                match self.as_kmh_range() {
                    ValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            // convert ETSI speed to `ValueRange` in km/h
            pub fn as_kmh_range(&self) -> ValueRange {
                if self.is_unavailable() {
                    ValueRange::Unavailable
                } else if self.is_out_of_range() {
                    ValueRange::OutOfRange
                } else {
                    ValueRange::Value(self.as_kmh())
                }
            }

            /// create ETSI speed from km/h
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_kmh(value: f32) -> Result<Self, alloc::string::String> {
                Self::from_mps(value / MPS_TO_KMH_FACTOR)
            }

            /// create ETSI speed from `ValueRange` in km/h
            pub fn from_kmh_range(value: ValueRange) -> Self {
                match value {
                    ValueRange::Value(value) => {
                        Self::from_mps_range(ValueRange::Value(value / MPS_TO_KMH_FACTOR))
                    }
                    ValueRange::OutOfRange => Self::out_of_range(),
                    ValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "outofrange" value
            pub fn out_of_range() -> Self {
                Self($outofrange)
            }

            /// determines if the ETSI value is special "outofrange" value or outside value range
            pub fn is_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $outofrange)
                    || Self::CONSTRAINTS
                        .value()
                        .is_some_and(|constraints| !constraints.constraint.in_bound(&self.0))
            }

            /// determines if the value in mps is outside the valid value range
            pub fn is_mps_out_of_range(value: f32) -> bool {
                let converted = Self((value * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_out_of_range() || converted.is_unavailable()
            }

            /// determines if the value in kmh is outside the valid value range
            pub fn is_kmh_out_of_range(value: f32) -> bool {
                let converted = Self((value / MPS_TO_KMH_FACTOR * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_out_of_range() || converted.is_unavailable()
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_mps()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_mps()
            }
        }

        impl From<ValueRange> for $t {
            fn from(other: ValueRange) -> Self {
                Self::from_mps_range(other)
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_mps(value)
            }
        }
    };
}

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "negative outofrange", "positive outofrange" and "unavailable" value
#[cfg(feature = "_cdd_2_2_1")]
macro_rules! etsi_to_mps_pos_neg_outofrange_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $negative_outofrange:expr, $positive_outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI speed to m/s
            #[must_use]
            pub fn as_mps(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI speed to m/s or `None` if "negative outofrange", "positive outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_mps(&self) -> Option<f32> {
                match self.as_extended_mps_range() {
                    ExtendedValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI speed to `ExtendedValueRange` in m/s
            #[must_use]
            pub fn as_extended_mps_range(&self) -> ExtendedValueRange {
                if self.is_unavailable() {
                    ExtendedValueRange::Unavailable
                } else if self.is_negative_out_of_range() {
                    ExtendedValueRange::NegativeOutOfRange
                } else if self.is_positive_out_of_range() {
                    ExtendedValueRange::PositiveOutOfRange
                } else {
                    ExtendedValueRange::Value(self.as_mps())
                }
            }

            /// create ETSI speed from m/s
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_mps(value: f32) -> Result<Self, alloc::string::String> {
                let converted = Self::from_extended_mps_range(ExtendedValueRange::Value(value));

                if converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
                {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI speed from `ExtendedValueRange` in m/s
            pub fn from_extended_mps_range(value: ExtendedValueRange) -> Self {
                match value {
                    ExtendedValueRange::Value(value) => {
                        #[allow(clippy::cast_possible_truncation)]
                        let etsi_val = Self((value * $conv) as $tt);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_unavailable() {
                            return if $unavailable > $positive_outofrange {
                                Self::positive_out_of_range()
                            } else {
                                Self::negative_out_of_range()
                            };
                        }

                        if etsi_val.is_negative_out_of_range() {
                            return Self::negative_out_of_range();
                        }

                        if etsi_val.is_positive_out_of_range() {
                            return Self::positive_out_of_range();
                        }

                        etsi_val
                    }
                    ExtendedValueRange::NegativeOutOfRange => Self::negative_out_of_range(),
                    ExtendedValueRange::PositiveOutOfRange => Self::positive_out_of_range(),
                    ExtendedValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// convert ETSI speed to km/h
            #[must_use]
            pub fn as_kmh(&self) -> f32 {
                self.as_mps() * MPS_TO_KMH_FACTOR
            }

            /// convert ETSI speed to km/h or `None` if "negative outofrange", "positive outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_kmh(&self) -> Option<f32> {
                match self.as_extended_kmh_range() {
                    ExtendedValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            // convert ETSI speed to `ExtendedValueRange` in km/h
            pub fn as_extended_kmh_range(&self) -> ExtendedValueRange {
                if self.is_unavailable() {
                    ExtendedValueRange::Unavailable
                } else if self.is_negative_out_of_range() {
                    ExtendedValueRange::NegativeOutOfRange
                } else if self.is_positive_out_of_range() {
                    ExtendedValueRange::PositiveOutOfRange
                } else {
                    ExtendedValueRange::Value(self.as_kmh())
                }
            }

            /// create ETSI speed from km/h
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_kmh(value: f32) -> Result<Self, alloc::string::String> {
                Self::from_mps(value / MPS_TO_KMH_FACTOR)
            }

            /// create ETSI speed from `ExtendedValueRange` in km/h
            pub fn from_extended_kmh_range(value: ExtendedValueRange) -> Self {
                match value {
                    ExtendedValueRange::Value(value) => Self::from_extended_mps_range(
                        ExtendedValueRange::Value(value / MPS_TO_KMH_FACTOR),
                    ),
                    ExtendedValueRange::NegativeOutOfRange => Self::negative_out_of_range(),
                    ExtendedValueRange::PositiveOutOfRange => Self::positive_out_of_range(),
                    ExtendedValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "negative_outofrange" value
            pub fn negative_out_of_range() -> Self {
                Self($negative_outofrange)
            }

            /// determines if the ETSI value is special "negative_outofrange" value, or below value range
            pub fn is_negative_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $negative_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_start()
                            .is_some_and(|&lower_bound| i128::from(self.0) < lower_bound)
                    })
            }

            /// create ETSI type with "positive_outofrange" value
            pub fn positive_out_of_range() -> Self {
                Self($positive_outofrange)
            }

            /// determines if the ETSI value is special "positive_outofrange" value, or above value range
            pub fn is_positive_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $positive_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_end()
                            .is_some_and(|&upper_bound| i128::from(self.0) > upper_bound)
                    })
            }

            /// determines if the value in mps is outside the valid value range
            pub fn is_mps_out_of_range(value: f32) -> bool {
                let converted = Self((value * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
            }

            /// determines if the value in kmh is outside the valid value range
            pub fn is_kmh_out_of_range(value: f32) -> bool {
                let converted = Self((value / MPS_TO_KMH_FACTOR * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_mps()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_mps()
            }
        }

        impl From<ExtendedValueRange> for $t {
            fn from(other: ExtendedValueRange) -> Self {
                Self::from_extended_mps_range(other)
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_mps(value)
            }
        }
    };
}

#[cfg(feature = "cpm_1")]
etsi_to_mps_outofrange_unavailable!(
    cpm_1::cpm_pdu_descriptions::SpeedValueExtended,
    i16,
    100.,
    16_382,
    16_383
); // Unit: 0,01 m/s, outofrange value only defined in TR 103 562 Annex C (missing in ASN.1)
#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_mps_unavailable!(cdd_1_3_1_1::its_container::SpeedValue, u16, 100., 16_383); // Unit: 0,01 m/s
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_mps_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::SpeedValue,
    u16,
    100.,
    16_382,
    16_383
); // Unit: 0,01 m/s

#[cfg(feature = "_cdd_2_2_1")]
etsi_to_mps_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::VelocityComponentValue,
    i16,
    100.,
    -16_383,
    16_382,
    16_383
); // Unit: 0,01 m/s

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_mps_outofrange_unavailable!(
    cdd_1_3_1_1::its_container::SpeedConfidence,
    u8,
    100.,
    126,
    127
); // Unit: 0,01 m/s
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_mps_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::SpeedConfidence, u8, 100., 126, 127); // Unit: 0,01 m/s

#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_mps_unavailable!(dsrc_2_2_1::etsi_its_dsrc::Velocity, u16, 50., 8191); // Unit: 0.02 m/s
#[cfg(feature = "_dsrc_2_2_1")]
etsi_to_mps_outofrange_unavailable!(dsrc_2_2_1::etsi_its_dsrc::SpeedAdvice, u16, 10., 499, 500); // Unit: 0.1 m/s

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "unavailable" value
#[cfg(feature = "_cdd_1_3_1_1")]
macro_rules! etsi_to_mpss_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI acceleration to m/s/s
            #[must_use]
            pub fn as_mpss(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI acceleration to m/s/s or `None` if "unavailable"
            #[must_use]
            pub fn try_as_mpss(&self) -> Option<f32> {
                if self.is_unavailable() {
                    None
                } else {
                    Some(self.as_mpss())
                }
            }

            /// create ETSI acceleration from m/s/s
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_mpss(value: f32) -> Result<Self, alloc::string::String> {
                use rasn::AsnType;

                #[allow(clippy::cast_possible_truncation)]
                let etsi_val = (value * $conv) as $tt;

                if let Some(constraints) = Self::CONSTRAINTS.value() {
                    if !constraints.constraint.in_bound(&etsi_val) {
                        return Err(alloc::format!("Value out of bounds"));
                    }
                }

                // Not all "unavailable" values are positive, but always at the very edge of the allowed value range.
                // So by checking for constraints first, we can use a strict equals condition.
                if etsi_val == $unavailable {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(Self(etsi_val))
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_mpss()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_mpss()
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_mpss(value)
            }
        }
    };
}

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "outofrange" and "unavailable" value
#[cfg(any(feature = "_cdd_1_3_1_1", feature = "_cdd_2_2_1"))]
macro_rules! etsi_to_mpss_outofrange_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI acceleration to m/s/s
            #[must_use]
            pub fn as_mpss(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI acceleration to m/s/s or `None` if "outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_mpss(&self) -> Option<f32> {
                match self.as_mpss_range() {
                    ValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI acceleration to `ValueRange` in m/s/s
            #[must_use]
            pub fn as_mpss_range(&self) -> ValueRange {
                if self.is_unavailable() {
                    ValueRange::Unavailable
                } else if self.is_out_of_range() {
                    ValueRange::OutOfRange
                } else {
                    ValueRange::Value(self.as_mpss())
                }
            }

            /// create ETSI acceleration from m/s/s
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_mpss(value: f32) -> Result<Self, alloc::string::String> {
                let converted = Self::from_mpss_range(ValueRange::Value(value));

                if converted.is_out_of_range() || converted.is_unavailable() {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI acceleration from `ValueRange` in m/s/s
            pub fn from_mpss_range(value: ValueRange) -> Self {
                match value {
                    ValueRange::Value(value) => {
                        #[allow(clippy::cast_possible_truncation)]
                        let etsi_val = Self((value * $conv) as $tt);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_out_of_range() || etsi_val.is_unavailable() {
                            return Self::out_of_range();
                        }

                        etsi_val
                    }
                    ValueRange::OutOfRange => Self::out_of_range(),
                    ValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "outofrange" value
            pub fn out_of_range() -> Self {
                Self($outofrange)
            }

            /// determines if the ETSI value is special "outofrange" value or outside value range
            pub fn is_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $outofrange)
                    || Self::CONSTRAINTS
                        .value()
                        .is_some_and(|constraints| !constraints.constraint.in_bound(&self.0))
            }

            /// determines if the value in m/s/s is outside the valid value range
            pub fn is_mpss_out_of_range(value: f32) -> bool {
                let converted = Self((value * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_out_of_range() || converted.is_unavailable()
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_mpss()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_mpss()
            }
        }

        impl From<ValueRange> for $t {
            fn from(other: ValueRange) -> Self {
                Self::from_mpss_range(other)
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_mpss(value)
            }
        }
    };
}

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "negative outofrange", "positive outofrange" and "unavailable" value
#[cfg(feature = "_cdd_2_2_1")]
macro_rules! etsi_to_mpss_pos_neg_outofrange_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $negative_outofrange:expr, $positive_outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI acceleration to m/s/s
            #[must_use]
            pub fn as_mpss(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI acceleration to m/s/s or `None` if "negative outofrange", "positive outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_mpss(&self) -> Option<f32> {
                match self.as_extended_mpss_range() {
                    ExtendedValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI acceleration to `ExtendedValueRange` in m/s/s
            #[must_use]
            pub fn as_extended_mpss_range(&self) -> ExtendedValueRange {
                if self.is_unavailable() {
                    ExtendedValueRange::Unavailable
                } else if self.is_negative_out_of_range() {
                    ExtendedValueRange::NegativeOutOfRange
                } else if self.is_positive_out_of_range() {
                    ExtendedValueRange::PositiveOutOfRange
                } else {
                    ExtendedValueRange::Value(self.as_mpss())
                }
            }

            /// create ETSI acceleration from m/s/s
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_mpss(value: f32) -> Result<Self, alloc::string::String> {
                let converted = Self::from_extended_mpss_range(ExtendedValueRange::Value(value));

                if converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
                {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI acceleration from `ExtendedValueRange` in m/s/s
            pub fn from_extended_mpss_range(value: ExtendedValueRange) -> Self {
                match value {
                    ExtendedValueRange::Value(value) => {
                        #[allow(clippy::cast_possible_truncation)]
                        let etsi_val = Self((value * $conv) as $tt);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_unavailable() {
                            return if $unavailable > $positive_outofrange {
                                Self::positive_out_of_range()
                            } else {
                                Self::negative_out_of_range()
                            };
                        }

                        if etsi_val.is_negative_out_of_range() {
                            return Self::negative_out_of_range();
                        }

                        if etsi_val.is_positive_out_of_range() {
                            return Self::positive_out_of_range();
                        }

                        etsi_val
                    }
                    ExtendedValueRange::NegativeOutOfRange => Self::negative_out_of_range(),
                    ExtendedValueRange::PositiveOutOfRange => Self::positive_out_of_range(),
                    ExtendedValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "negative_outofrange" value
            pub fn negative_out_of_range() -> Self {
                Self($negative_outofrange)
            }

            /// determines if the ETSI value is special "negative_outofrange" value, or below value range
            pub fn is_negative_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $negative_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_start()
                            .is_some_and(|&lower_bound| i128::from(self.0) < lower_bound)
                    })
            }

            /// create ETSI type with "positive_outofrange" value
            pub fn positive_out_of_range() -> Self {
                Self($positive_outofrange)
            }

            /// determines if the ETSI value is special "positive_outofrange" value, or above value range
            pub fn is_positive_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $positive_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_end()
                            .is_some_and(|&upper_bound| i128::from(self.0) > upper_bound)
                    })
            }

            /// determines if the value in m/s/s is outside the valid value range
            pub fn is_mpss_out_of_range(value: f32) -> bool {
                let converted = Self((value * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_mpss()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_mpss()
            }
        }

        impl From<ExtendedValueRange> for $t {
            fn from(other: ExtendedValueRange) -> Self {
                Self::from_extended_mpss_range(other)
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_mpss(value)
            }
        }
    };
}

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_mpss_unavailable!(
    cdd_1_3_1_1::its_container::LongitudinalAccelerationValue,
    i16,
    10.,
    161
); // Unit: 0,1 m/s^2
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_mpss_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::LongitudinalAccelerationValue,
    i16,
    10.,
    -160,
    160,
    161
); // Unit: 0,1 m/s^2
#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_mpss_unavailable!(
    cdd_1_3_1_1::its_container::LateralAccelerationValue,
    i16,
    10.,
    161
); // Unit: 0,1 m/s^2
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_mpss_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::LateralAccelerationValue,
    i16,
    10.,
    -160,
    160,
    161
); // Unit: 0,1 m/s^2
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_mpss_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::AccelerationValue,
    i16,
    10.,
    -160,
    160,
    161
); // Unit: 0,1 m/s^2

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_mpss_unavailable!(
    cdd_1_3_1_1::its_container::VerticalAccelerationValue,
    i16,
    10.,
    161
); // Unit: 0,1 m/s^2
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_mpss_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::VerticalAccelerationValue,
    i16,
    10.,
    -160,
    160,
    161
); // Unit: 0,1 m/s^2

#[cfg(feature = "_cdd_2_2_1")]
etsi_to_mpss_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::AccelerationMagnitudeValue,
    u8,
    10.,
    160,
    161
); // Unit: 0,1 m/s^2

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_to_mpss_outofrange_unavailable!(
    cdd_1_3_1_1::its_container::AccelerationConfidence,
    u8,
    10.,
    101,
    102
); // Unit: 0,1 m/s^2
#[cfg(feature = "_cdd_2_2_1")]
etsi_to_mpss_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::AccelerationConfidence,
    u8,
    10.,
    101,
    102
); // Unit: 0,1 m/s^2

/// Check for unavailable data of ETSI type `t` (which has underlying data type `tt`)
#[cfg(any(feature = "_cdd_1_3_1_1", feature = "_cdd_2_2_1"))]
macro_rules! etsi_raw_unavailable {
    ($t:ty, $tt:ty, $unavailable:expr) => {
        impl $t {
            /// get ETSI data or `None` if "unavailable"
            #[must_use]
            pub fn try_as_raw(&self) -> Option<$tt> {
                if self.is_unavailable() {
                    None
                } else {
                    Some(self.0)
                }
            }

            ///  create ETSI data from raw value
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_raw(value: $tt) -> Result<Self, alloc::string::String> {
                use rasn::AsnType;

                if let Some(constraints) = Self::CONSTRAINTS.value() {
                    if !constraints.constraint.in_bound(&value) {
                        return Err(alloc::format!("Value out of bounds"));
                    }
                }

                // Not all "unavailable" values are positive, but always at the very edge of the allowed value range.
                // So by checking for constraints first, we can use a strict equals condition.
                if value == $unavailable {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(Self(value))
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }
        }

        impl From<&$t> for $tt {
            fn from(other: &$t) -> $tt {
                other.0
            }
        }
        impl From<$t> for $tt {
            fn from(other: $t) -> $tt {
                other.0
            }
        }

        impl TryFrom<$tt> for $t {
            type Error = alloc::string::String;

            fn try_from(value: $tt) -> Result<Self, Self::Error> {
                Self::from_raw(value)
            }
        }
    };
}

/// Check for "outofrange" and "unavailable" data of ETSI type `t` (which has underlying data type `tt`)
#[cfg(feature = "_cdd_2_2_1")]
macro_rules! etsi_raw_outofrange_unavailable {
    ($t:ty, $tt:ty, $outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// get ETSI data or `None` if "outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_raw(&self) -> Option<$tt> {
                match self.as_raw_range() {
                    ValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI data to `ValueRange` of raw values
            #[must_use]
            pub fn as_raw_range(&self) -> ValueRange<$tt> {
                if self.is_unavailable() {
                    ValueRange::Unavailable
                } else if self.is_out_of_range() {
                    ValueRange::OutOfRange
                } else {
                    ValueRange::Value(self.0)
                }
            }

            /// create ETSI data from raw value
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_raw(value: $tt) -> Result<Self, alloc::string::String> {
                let converted = Self::from_raw_range(ValueRange::Value(value));

                if converted.is_out_of_range() || converted.is_unavailable() {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI data from `ValueRange` of raw values
            pub fn from_raw_range(value: ValueRange<$tt>) -> Self {
                match value {
                    ValueRange::Value(value) => {
                        let etsi_val = Self(value);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_out_of_range() || etsi_val.is_unavailable() {
                            return Self::out_of_range();
                        }

                        etsi_val
                    }
                    ValueRange::OutOfRange => Self::out_of_range(),
                    ValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "outofrange" value
            pub fn out_of_range() -> Self {
                Self($outofrange)
            }

            /// determines if the ETSI value is special "outofrange" value or outside value range
            pub fn is_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $outofrange)
                    || Self::CONSTRAINTS
                        .value()
                        .is_some_and(|constraints| !constraints.constraint.in_bound(&self.0))
            }

            /// determines if the value is outside the valid value range
            pub fn is_raw_out_of_range(value: f32) -> bool {
                let converted = Self(value as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_out_of_range() || converted.is_unavailable()
            }
        }

        impl From<&$t> for $tt {
            fn from(other: &$t) -> $tt {
                other.0
            }
        }
        impl From<$t> for $tt {
            fn from(other: $t) -> $tt {
                other.0
            }
        }

        impl From<ValueRange<$tt>> for $t {
            fn from(other: ValueRange<$tt>) -> Self {
                Self::from_raw_range(other)
            }
        }

        impl TryFrom<$tt> for $t {
            type Error = alloc::string::String;

            fn try_from(value: $tt) -> Result<Self, Self::Error> {
                Self::from_raw(value)
            }
        }
    };
}

/// Check for "negative outofrange", "positive outofrange" and "unavailable" data of ETSI type `t` (which has underlying data type `tt`)
#[cfg(feature = "_cdd_2_2_1")]
macro_rules! etsi_raw_pos_neg_outofrange_unavailable {
    ($t:ty, $tt:ty, $negative_outofrange:expr, $positive_outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// get ETSI data or `None` if "negative outofrange", "positive outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_raw(&self) -> Option<$tt> {
                match self.as_extended_raw_range() {
                    ExtendedValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI data to `ExtendedValueRange` of raw values
            #[must_use]
            pub fn as_extended_raw_range(&self) -> ExtendedValueRange<$tt> {
                if self.is_unavailable() {
                    ExtendedValueRange::Unavailable
                } else if self.is_negative_out_of_range() {
                    ExtendedValueRange::NegativeOutOfRange
                } else if self.is_positive_out_of_range() {
                    ExtendedValueRange::PositiveOutOfRange
                } else {
                    ExtendedValueRange::Value(self.0)
                }
            }

            /// create ETSI data from raw value
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_raw(value: $tt) -> Result<Self, alloc::string::String> {
                let converted = Self::from_extended_raw_range(ExtendedValueRange::Value(value));

                if converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
                {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI data from `ExtendedValueRange` of raw values
            pub fn from_extended_raw_range(value: ExtendedValueRange<$tt>) -> Self {
                match value {
                    ExtendedValueRange::Value(value) => {
                        let etsi_val = Self(value);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_unavailable() {
                            return if $unavailable > $positive_outofrange {
                                Self::positive_out_of_range()
                            } else {
                                Self::negative_out_of_range()
                            };
                        }

                        if etsi_val.is_negative_out_of_range() {
                            return Self::negative_out_of_range();
                        }

                        if etsi_val.is_positive_out_of_range() {
                            return Self::positive_out_of_range();
                        }

                        etsi_val
                    }
                    ExtendedValueRange::NegativeOutOfRange => Self::negative_out_of_range(),
                    ExtendedValueRange::PositiveOutOfRange => Self::positive_out_of_range(),
                    ExtendedValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "negative_outofrange" value
            pub fn negative_out_of_range() -> Self {
                Self($negative_outofrange)
            }

            /// determines if the ETSI value is special "negative_outofrange" value, or below value range
            pub fn is_negative_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $negative_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_start()
                            .is_some_and(|&lower_bound| i128::from(self.0) < lower_bound)
                    })
            }

            /// create ETSI type with "positive_outofrange" value
            pub fn positive_out_of_range() -> Self {
                Self($positive_outofrange)
            }

            /// determines if the ETSI value is special "positive_outofrange" value, or above value range
            pub fn is_positive_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $positive_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_end()
                            .is_some_and(|&upper_bound| i128::from(self.0) > upper_bound)
                    })
            }

            /// determines if the value is outside the valid value range
            pub fn is_raw_out_of_range(value: f32) -> bool {
                let converted = Self(value as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
            }
        }

        impl From<&$t> for $tt {
            fn from(other: &$t) -> $tt {
                other.0
            }
        }
        impl From<$t> for $tt {
            fn from(other: $t) -> $tt {
                other.0
            }
        }

        impl From<ExtendedValueRange<$tt>> for $t {
            fn from(other: ExtendedValueRange<$tt>) -> Self {
                Self::from_extended_raw_range(other)
            }
        }

        impl TryFrom<$tt> for $t {
            type Error = alloc::string::String;

            fn try_from(value: $tt) -> Result<Self, Self::Error> {
                Self::from_raw(value)
            }
        }
    };
}

#[cfg(feature = "_cdd_1_3_1_1")]
etsi_raw_unavailable!(cdd_1_3_1_1::its_container::CurvatureValue, i16, 1023);
#[cfg(feature = "_cdd_2_2_1")]
etsi_raw_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::CurvatureValue,
    i16,
    -1023,
    1022,
    1023
);

#[cfg(feature = "_cdd_2_2_1")]
etsi_raw_unavailable!(cdd_2_2_1::etsi_its_cdd::ConfidenceLevel, u8, 101); // Unit: percent
#[cfg(feature = "_cdd_2_2_1")]
etsi_raw_unavailable!(cdd_2_2_1::etsi_its_cdd::CorrelationCellValue, i8, 101); // Unit: the value is scaled by 100
#[cfg(feature = "_cdd_2_2_1")]
etsi_raw_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::NumberOfOccupants, u8, 126, 127); // Unit: 1 person

#[cfg(feature = "_cdd_2_2_1")]
etsi_raw_unavailable!(cdd_2_2_1::etsi_its_cdd::StabilityLossProbability, u8, 63); // Unit: 2 %
#[cfg(feature = "_cdd_2_2_1")]
etsi_raw_unavailable!(
    cdd_2_2_1::etsi_its_cdd::TrajectoryInterceptionProbability,
    u8,
    63
); // Unit: 2 %

/// Create conversions for ETSI type `t` with conversion factor `conv` and some "unavailable" value
#[cfg(any(
    feature = "cpm_1",
    feature = "_cdd_1_3_1_1",
    feature = "_cdd_2_2_1",
    feature = "_dsrc_2_2_1"
))]
macro_rules! angle_to_deg_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI WGS84AngleValue/ CartesianAngleValue to degrees
            #[must_use]
            pub fn as_deg(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI WGS84AngleValue/ CartesianAngleValue to degrees or `None` if "unavailable"
            #[must_use]
            pub fn try_as_deg(&self) -> Option<f32> {
                if self.is_unavailable() {
                    None
                } else {
                    Some(self.as_deg())
                }
            }

            /// create ETSI WGS84AngleValue/ CartesianAngleValue from degrees
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_deg(value: f32) -> Result<Self, alloc::string::String> {
                use rasn::AsnType;

                #[allow(clippy::cast_possible_truncation)]
                let etsi_val = (value * $conv) as $tt;

                if let Some(constraints) = Self::CONSTRAINTS.value() {
                    if !constraints.constraint.in_bound(&etsi_val) {
                        return Err(alloc::format!("Value out of bounds"));
                    }
                }

                // Not all "unavailable" values are positive, but always at the very edge of the allowed value range.
                // So by checking for constraints first, we can use a strict equals condition.
                if etsi_val == $unavailable {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(Self(etsi_val))
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_deg()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_deg()
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_deg(value)
            }
        }
    };
}

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "outofrange" and "unavailable" value
#[cfg(any(feature = "_cdd_1_3_1_1", feature = "_cdd_2_2_1"))]
macro_rules! angle_to_deg_outofrange_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI WGS84AngleValue/ CartesianAngleValue to degrees
            #[must_use]
            pub fn as_deg(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI WGS84AngleValue/ CartesianAngleValue to degrees or `None` if "outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_deg(&self) -> Option<f32> {
                match self.as_deg_range() {
                    ValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI WGS84AngleValue/ CartesianAngleValue to `ValueRange` in degrees
            #[must_use]
            pub fn as_deg_range(&self) -> ValueRange {
                if self.is_unavailable() {
                    ValueRange::Unavailable
                } else if self.is_out_of_range() {
                    ValueRange::OutOfRange
                } else {
                    ValueRange::Value(self.as_deg())
                }
            }

            /// create ETSI WGS84AngleValue/ CartesianAngleValue from degrees
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_deg(value: f32) -> Result<Self, alloc::string::String> {
                let converted = Self::from_deg_range(ValueRange::Value(value));

                if converted.is_out_of_range() || converted.is_unavailable() {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI WGS84AngleValue/ CartesianAngleValue from `ValueRange` in degrees
            pub fn from_deg_range(value: ValueRange) -> Self {
                match value {
                    ValueRange::Value(value) => {
                        #[allow(clippy::cast_possible_truncation)]
                        let etsi_val = Self((value * $conv) as $tt);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_out_of_range() || etsi_val.is_unavailable() {
                            return Self::out_of_range();
                        }

                        etsi_val
                    }
                    ValueRange::OutOfRange => Self::out_of_range(),
                    ValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "outofrange" value
            pub fn out_of_range() -> Self {
                Self($outofrange)
            }

            /// determines if the ETSI value is special "outofrange" value or outside value range
            pub fn is_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $outofrange)
                    || Self::CONSTRAINTS
                        .value()
                        .is_some_and(|constraints| !constraints.constraint.in_bound(&self.0))
            }

            /// determines if the value in degrees is outside the valid value range
            pub fn is_deg_out_of_range(value: f32) -> bool {
                let converted = Self((value * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_out_of_range() || converted.is_unavailable()
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_deg()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_deg()
            }
        }

        impl From<ValueRange> for $t {
            fn from(other: ValueRange) -> Self {
                Self::from_deg_range(other)
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_deg(value)
            }
        }
    };
}

/// Create conversions for ETSI type `t` (which has underlying data type `tt`) with conversion factor `conv` and some "negative outofrange", "positive outofrange" and "unavailable" value
#[cfg(feature = "_cdd_2_2_1")]
macro_rules! angle_to_deg_pos_neg_outofrange_unavailable {
    ($t:ty, $tt:ty, $conv:expr, $negative_outofrange:expr, $positive_outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI WGS84AngleValue/ CartesianAngleValue to degrees
            #[must_use]
            pub fn as_deg(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI WGS84AngleValue/ CartesianAngleValue to degrees or `None` if "negative outofrange", "positive outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_deg(&self) -> Option<f32> {
                match self.as_extended_deg_range() {
                    ExtendedValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI WGS84AngleValue/ CartesianAngleValue to `ExtendedValueRange` in degrees
            #[must_use]
            pub fn as_extended_deg_range(&self) -> ExtendedValueRange {
                if self.is_unavailable() {
                    ExtendedValueRange::Unavailable
                } else if self.is_negative_out_of_range() {
                    ExtendedValueRange::NegativeOutOfRange
                } else if self.is_positive_out_of_range() {
                    ExtendedValueRange::PositiveOutOfRange
                } else {
                    ExtendedValueRange::Value(self.as_deg())
                }
            }

            /// create ETSI WGS84AngleValue/ CartesianAngleValue from degrees
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_deg(value: f32) -> Result<Self, alloc::string::String> {
                let converted = Self::from_extended_deg_range(ExtendedValueRange::Value(value));

                if converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
                {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI WGS84AngleValue/ CartesianAngleValue from `ExtendedValueRange` in degrees
            pub fn from_extended_deg_range(value: ExtendedValueRange) -> Self {
                match value {
                    ExtendedValueRange::Value(value) => {
                        #[allow(clippy::cast_possible_truncation)]
                        let etsi_val = Self((value * $conv) as $tt);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_unavailable() {
                            return if $unavailable > $positive_outofrange {
                                Self::positive_out_of_range()
                            } else {
                                Self::negative_out_of_range()
                            };
                        }

                        if etsi_val.is_negative_out_of_range() {
                            return Self::negative_out_of_range();
                        }

                        if etsi_val.is_positive_out_of_range() {
                            return Self::positive_out_of_range();
                        }

                        etsi_val
                    }
                    ExtendedValueRange::NegativeOutOfRange => Self::negative_out_of_range(),
                    ExtendedValueRange::PositiveOutOfRange => Self::positive_out_of_range(),
                    ExtendedValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "negative_outofrange" value
            pub fn negative_out_of_range() -> Self {
                Self($negative_outofrange)
            }

            /// determines if the ETSI value is special "negative_outofrange" value, or below value range
            pub fn is_negative_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $negative_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_start()
                            .is_some_and(|&lower_bound| i128::from(self.0) < lower_bound)
                    })
            }

            /// create ETSI type with "positive_outofrange" value
            pub fn positive_out_of_range() -> Self {
                Self($positive_outofrange)
            }

            /// determines if the ETSI value is special "positive_outofrange" value, or above value range
            pub fn is_positive_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $positive_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_end()
                            .is_some_and(|&upper_bound| i128::from(self.0) > upper_bound)
                    })
            }

            /// determines if the value in degrees is outside the valid value range
            pub fn is_deg_out_of_range(value: f32) -> bool {
                let converted = Self((value * $conv) as $tt);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_deg()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_deg()
            }
        }

        impl From<ExtendedValueRange> for $t {
            fn from(other: ExtendedValueRange) -> Self {
                Self::from_extended_deg_range(other)
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_deg(value)
            }
        }
    };
}

#[cfg(feature = "_cdd_2_2_1")]
angle_to_deg_unavailable!(cdd_2_2_1::etsi_its_cdd::CartesianAngleValue, u16, 10., 3601); // Unit: 0,1 degrees
#[cfg(feature = "cpm_1")]
angle_to_deg_unavailable!(
    cpm_1::cpm_pdu_descriptions::CartesianAngleValue,
    u16,
    10.,
    3601
); // Unit: 0,1 degrees
#[cfg(feature = "cpm_1")]
angle_to_deg_unavailable!(cpm_1::cpm_pdu_descriptions::WGS84AngleValue, u16, 10., 3601); // Unit: 0,1 degrees
#[cfg(feature = "_cdd_2_2_1")]
angle_to_deg_unavailable!(cdd_2_2_1::etsi_its_cdd::Wgs84AngleValue, u16, 10., 3601); // Unit: 0,1 degrees
#[cfg(feature = "_dsrc_2_2_1")]
angle_to_deg_unavailable!(dsrc_2_2_1::etsi_its_dsrc::Angle, u16, 80., 28800); // Unit: 0.0125 degrees
#[cfg(feature = "_cdd_2_2_1")]
angle_to_deg_unavailable!(cdd_2_2_1::etsi_its_cdd::HeadingValue, u16, 10., 3601); // Unit: 0,1 degree
#[cfg(feature = "_cdd_1_3_1_1")]
angle_to_deg_unavailable!(cdd_1_3_1_1::its_container::HeadingValue, u16, 10., 3601); // Unit: 0,1 degree
#[cfg(feature = "_cdd_2_2_1")]
angle_to_deg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::HeadingConfidence,
    u8,
    10.,
    126,
    127
); // Unit: 0,1 degree
#[cfg(feature = "_cdd_1_3_1_1")]
angle_to_deg_outofrange_unavailable!(
    cdd_1_3_1_1::its_container::HeadingConfidence,
    u8,
    10.,
    126,
    127
); // Unit: 0,1 degree

#[cfg(feature = "_cdd_2_2_1")]
angle_to_deg_outofrange_unavailable!(cdd_2_2_1::etsi_its_cdd::AngleConfidence, u8, 10., 126, 127); // Unit: 0,1 degrees
#[cfg(feature = "cpm_1")]
angle_to_deg_outofrange_unavailable!(
    cpm_1::cpm_pdu_descriptions::AngleConfidence,
    u8,
    10.,
    126,
    127
); // Unit: 0,1 degrees

#[cfg(feature = "_cdd_2_2_1")]
angle_to_deg_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleValue,
    i16,
    (1. / 1.5),
    -511,
    511,
    512
); // Unit: 1,5 degree
#[cfg(feature = "_cdd_1_3_1_1")]
angle_to_deg_unavailable!(
    cdd_1_3_1_1::its_container::SteeringWheelAngleValue,
    i16,
    (1. / 1.5),
    512
); // Unit: 1,5 degree

#[cfg(feature = "_cdd_2_2_1")]
angle_to_deg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::SteeringWheelAngleConfidence,
    u8,
    (1. / 1.5),
    126,
    127
); // Unit: 1,5 degree
#[cfg(feature = "_cdd_1_3_1_1")]
angle_to_deg_outofrange_unavailable!(
    cdd_1_3_1_1::its_container::SteeringWheelAngleConfidence,
    u8,
    (1. / 1.5),
    126,
    127
); // Unit: 1,5 degree

#[cfg(feature = "_cdd_2_2_1")]
angle_to_deg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::Wgs84AngleConfidence,
    u8,
    10.,
    126,
    127
); // Unit: 0,1 degrees

#[cfg(feature = "_dsrc_2_2_1")]
angle_to_deg_unavailable!(
    dsrc_2_2_1::etsi_its_dsrc::MergeDivergeNodeAngle,
    i16,
    (1. / 1.5),
    -180
); // Unit: 1.5 degrees
#[cfg(feature = "_dsrc_2_2_1")]
angle_to_deg_unavailable!(
    dsrc_2_2_1::etsi_its_dsrc::RoadwayCrownAngle,
    i8,
    (1. / 0.3),
    -128
); // Unit: 0.3 degrees, unknown only defined in the description

/// Create conversions for ETSI type `t` with conversion factor `conv` and some "unavailable" value
#[cfg(feature = "_cdd_1_3_1_1")]
macro_rules! angle_to_degrate_unavailable {
    ($t:ty, $conv:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI YawRateValue to degrees per second
            #[must_use]
            pub fn as_deg_rate(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI YawRateValue to degrees per second or `None` if "unavailable"
            #[must_use]
            pub fn try_as_deg_rate(&self) -> Option<f32> {
                if self.is_unavailable() {
                    None
                } else {
                    Some(self.as_deg_rate())
                }
            }

            /// create ETSI YawRateValue from degrees per second
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_deg_rate(value: f32) -> Result<Self, alloc::string::String> {
                use rasn::AsnType;

                #[allow(clippy::cast_possible_truncation)]
                let etsi_val = (value * $conv) as i16;

                if let Some(constraints) = Self::CONSTRAINTS.value() {
                    if !constraints.constraint.in_bound(&etsi_val) {
                        return Err(alloc::format!("Value out of bounds"));
                    }
                }

                // Not all "unavailable" values are positive, but always at the very edge of the allowed value range.
                // So by checking for constraints first, we can use a strict equals condition.
                if etsi_val == $unavailable {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(Self(etsi_val))
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_deg_rate()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_deg_rate()
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_deg_rate(value)
            }
        }
    };
}

/// Create conversions for ETSI type `t` with conversion factor `conv` and some "negative outofrange", "positive outofrange" and "unavailable" value
#[cfg(feature = "_cdd_2_2_1")]
macro_rules! angle_to_degrate_pos_neg_outofrange_unavailable {
    ($t:ty, $conv:expr, $negative_outofrange:expr, $positive_outofrange:expr, $unavailable:expr) => {
        impl $t {
            /// convert ETSI YawRateValue to degrees per second
            #[must_use]
            pub fn as_deg_rate(&self) -> f32 {
                f32::from(self.0) / $conv
            }

            /// convert ETSI YawRateValue to degrees per second or `None` if "negative outofrange", "positive outofrange" or "unavailable"
            #[must_use]
            pub fn try_as_deg_rate(&self) -> Option<f32> {
                match self.as_extended_deg_rate_range() {
                    ExtendedValueRange::Value(value) => Some(value),
                    _ => None,
                }
            }

            /// convert ETSI YawRateValue to `ExtendedValueRange` in degrees per second
            #[must_use]
            pub fn as_extended_deg_rate_range(&self) -> ExtendedValueRange {
                if self.is_unavailable() {
                    ExtendedValueRange::Unavailable
                } else if self.is_negative_out_of_range() {
                    ExtendedValueRange::NegativeOutOfRange
                } else if self.is_positive_out_of_range() {
                    ExtendedValueRange::PositiveOutOfRange
                } else {
                    ExtendedValueRange::Value(self.as_deg_rate())
                }
            }

            /// create ETSI YawRateValue from degrees per second
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_deg_rate(value: f32) -> Result<Self, alloc::string::String> {
                let converted =
                    Self::from_extended_deg_rate_range(ExtendedValueRange::Value(value));

                if converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
                {
                    return Err(alloc::format!("Value out of bounds"));
                }

                Ok(converted)
            }

            /// create ETSI YawRateValue from `ExtendedValueRange` in degrees per second
            pub fn from_extended_deg_rate_range(value: ExtendedValueRange) -> Self {
                match value {
                    ExtendedValueRange::Value(value) => {
                        #[allow(clippy::cast_possible_truncation)]
                        let etsi_val = Self((value * $conv) as i16);

                        // When conversion directly hit $unavailable it should still be handled as out of range
                        if etsi_val.is_unavailable() {
                            return if $unavailable > $positive_outofrange {
                                Self::positive_out_of_range()
                            } else {
                                Self::negative_out_of_range()
                            };
                        }

                        if etsi_val.is_negative_out_of_range() {
                            return Self::negative_out_of_range();
                        }

                        if etsi_val.is_positive_out_of_range() {
                            return Self::positive_out_of_range();
                        }

                        etsi_val
                    }
                    ExtendedValueRange::NegativeOutOfRange => Self::negative_out_of_range(),
                    ExtendedValueRange::PositiveOutOfRange => Self::positive_out_of_range(),
                    ExtendedValueRange::Unavailable => Self::unavailable(),
                }
            }

            /// create ETSI type with "unavailable" value
            pub fn unavailable() -> Self {
                Self($unavailable)
            }

            /// determines if the ETSI value is special "unavailable" value
            pub fn is_unavailable(&self) -> bool {
                self.0 == $unavailable
            }

            /// create ETSI type with "negative_outofrange" value
            pub fn negative_out_of_range() -> Self {
                Self($negative_outofrange)
            }

            /// determines if the ETSI value is special "negative_outofrange" value, or below value range
            pub fn is_negative_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $negative_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_start()
                            .is_some_and(|&lower_bound| i128::from(self.0) < lower_bound)
                    })
            }

            /// create ETSI type with "positive_outofrange" value
            pub fn positive_out_of_range() -> Self {
                Self($positive_outofrange)
            }

            /// determines if the ETSI value is special "positive_outofrange" value, or above value range
            pub fn is_positive_out_of_range(&self) -> bool {
                use rasn::AsnType as _;

                (self.0 == $positive_outofrange)
                    || Self::CONSTRAINTS.value().is_some_and(|constraints| {
                        constraints
                            .constraint
                            .as_end()
                            .is_some_and(|&upper_bound| i128::from(self.0) > upper_bound)
                    })
            }

            /// determines if the value in degrees per second is outside the valid value range
            pub fn is_deg_out_of_range(value: f32) -> bool {
                let converted = Self((value * $conv) as i16);
                // When conversion directly hit $unavailable it should still be handled as out of range
                converted.is_negative_out_of_range()
                    || converted.is_positive_out_of_range()
                    || converted.is_unavailable()
            }
        }

        impl From<&$t> for f32 {
            fn from(other: &$t) -> f32 {
                other.as_deg_rate()
            }
        }
        impl From<$t> for f32 {
            fn from(other: $t) -> f32 {
                other.as_deg_rate()
            }
        }

        impl From<ExtendedValueRange> for $t {
            fn from(other: ExtendedValueRange) -> Self {
                Self::from_extended_deg_rate_range(other)
            }
        }

        impl TryFrom<f32> for $t {
            type Error = alloc::string::String;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                Self::from_deg_rate(value)
            }
        }
    };
}

#[cfg(feature = "_cdd_2_2_1")]
angle_to_degrate_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::YawRateValue,
    100.,
    -32766,
    32766,
    32767
); // Unit: 0,01 degree per second
#[cfg(feature = "_cdd_1_3_1_1")]
angle_to_degrate_unavailable!(cdd_1_3_1_1::its_container::YawRateValue, 100., 32767); // Unit: 0,01 degree per second

#[cfg(feature = "_cdd_2_2_1")]
angle_to_degrate_pos_neg_outofrange_unavailable!(
    cdd_2_2_1::etsi_its_cdd::CartesianAngularVelocityComponentValue,
    1.,
    -255,
    255,
    256
); // Unit: degree/s

// DeltaTime: unit 10 seconds, clamping to -121 for <-20 minutes and +120 for >+20 minutes, -122 for unavailable
#[cfg(feature = "_dsrc_2_2_1")]
impl dsrc_2_2_1::etsi_its_dsrc::DeltaTime {
    /// convert ETSI DeltaTime to seconds
    #[must_use]
    pub fn as_sec(&self) -> i16 {
        i16::from(self.0) * 10
    }

    /// convert ETSI DeltaTime to seconds or `None` if "unavailable"
    #[must_use]
    pub fn try_as_sec(&self) -> Option<i16> {
        if self.is_unavailable() {
            None
        } else {
            Some(self.as_sec())
        }
    }

    /// create ETSI DeltaTime from seconds, clamping at min. and max. bounds
    #[must_use]
    pub fn from_sec(value: i16) -> Self {
        #[allow(clippy::cast_possible_truncation)]
        let etsi_val = (value / 10) as i8;

        Self(etsi_val.clamp(-121, 120))
    }

    /// create ETSI type with "unavailable" value
    pub fn unavailable() -> Self {
        Self(-122)
    }

    /// determines if the ETSI value is special "unavailable" value
    pub fn is_unavailable(&self) -> bool {
        self.0 == -122
    }
}

#[cfg(feature = "_dsrc_2_2_1")]
impl From<&dsrc_2_2_1::etsi_its_dsrc::DeltaTime> for i16 {
    fn from(other: &dsrc_2_2_1::etsi_its_dsrc::DeltaTime) -> i16 {
        other.as_sec()
    }
}
#[cfg(feature = "_dsrc_2_2_1")]
impl From<dsrc_2_2_1::etsi_its_dsrc::DeltaTime> for i16 {
    fn from(other: dsrc_2_2_1::etsi_its_dsrc::DeltaTime) -> i16 {
        other.as_sec()
    }
}

// DSecond: unit milliseconds, 65535 for unavailable
#[cfg(feature = "_dsrc_2_2_1")]
impl dsrc_2_2_1::etsi_its_dsrc::DSecond {
    /// convert ETSI DeltaTime to milliseconds
    #[must_use]
    pub fn as_millis(&self) -> u16 {
        self.0
    }

    /// convert ETSI DeltaTime to milliseconds or `None` if "unavailable"
    #[must_use]
    pub fn try_as_millis(&self) -> Option<u16> {
        if self.is_unavailable() {
            None
        } else {
            Some(self.as_millis())
        }
    }

    /// create ETSI DSecond from milliseconds
    ///
    /// # Errors
    /// human-readable string when input value is out of bounds
    pub fn from_millis(value: u16) -> Result<Self, alloc::string::String> {
        // ASN.1 bounds are bigger than allowed values (0..59999 for normal values, 60000..60999 for leap seconds)

        if value > 60999 {
            return Err(alloc::format!("Value out of bounds"));
        }

        Ok(Self(value))
    }

    /// create ETSI type with "unavailable" value
    pub fn unavailable() -> Self {
        Self(65535)
    }

    /// determines if the ETSI value is special "unavailable" value
    pub fn is_unavailable(&self) -> bool {
        self.0 == 65535
    }
}

#[cfg(feature = "_dsrc_2_2_1")]
impl From<&dsrc_2_2_1::etsi_its_dsrc::DSecond> for u16 {
    fn from(other: &dsrc_2_2_1::etsi_its_dsrc::DSecond) -> u16 {
        other.as_millis()
    }
}
#[cfg(feature = "_dsrc_2_2_1")]
impl From<dsrc_2_2_1::etsi_its_dsrc::DSecond> for u16 {
    fn from(other: dsrc_2_2_1::etsi_its_dsrc::DSecond) -> u16 {
        other.as_millis()
    }
}

// TimeMark: unit 1/10 of a second, 36001 for unknown, 36000 for out-of-range
#[cfg(feature = "_dsrc_2_2_1")]
impl dsrc_2_2_1::etsi_its_dsrc::TimeMark {
    const CONV_FACTOR: u32 = 100;
    const UNKNOWN: u16 = 36001;
    const OUT_OF_RANGE: u16 = 36000;

    /// convert ETSI TimeMark to milliseconds
    #[must_use]
    pub fn as_millis(&self) -> u32 {
        self.0 as u32 * Self::CONV_FACTOR
    }

    /// convert ETSI TimeMark to milliseconds or `None` if "unknown"
    #[must_use]
    pub fn try_as_millis(&self) -> Option<u32> {
        if self.is_unknown() {
            None
        } else {
            Some(self.as_millis())
        }
    }

    /// create ETSI TimeMark from milliseconds
    ///
    /// # Errors
    /// human-readable string when input value is out of bounds
    pub fn from_millis(value: u32) -> Result<Self, alloc::string::String> {
        #[allow(clippy::cast_possible_truncation)]
        let etsi_val = (value / Self::CONV_FACTOR) as u16;

        // ASN.1 bounds are bigger than allowed values (0..35990 for normal values, 35991..35999 for leap seconds)
        if etsi_val > 35999 {
            return Err(alloc::format!("Value out of bounds"));
        }

        Ok(Self(etsi_val))
    }

    /// create ETSI type with "unknown" value
    pub fn unknown() -> Self {
        Self(Self::UNKNOWN)
    }

    /// determines if the ETSI value is special "unknown" value
    pub fn is_unknown(&self) -> bool {
        self.0 == Self::UNKNOWN
    }

    /// create ETSI type with "out-of-range" value
    pub fn out_of_range() -> Self {
        Self(Self::OUT_OF_RANGE)
    }

    /// determines if the ETSI value is special "out-of-range" value
    pub fn is_out_of_range(&self) -> bool {
        self.0 == Self::OUT_OF_RANGE
    }
}

#[cfg(feature = "_dsrc_2_2_1")]
impl From<&dsrc_2_2_1::etsi_its_dsrc::TimeMark> for u32 {
    fn from(other: &dsrc_2_2_1::etsi_its_dsrc::TimeMark) -> u32 {
        other.as_millis()
    }
}
#[cfg(feature = "_dsrc_2_2_1")]
impl From<dsrc_2_2_1::etsi_its_dsrc::TimeMark> for u32 {
    fn from(other: dsrc_2_2_1::etsi_its_dsrc::TimeMark) -> u32 {
        other.as_millis()
    }
}

/// Create conversions for PathDeltaTime
///
/// Value range is 1..65535 (extensible), so u16 fits currently, but u32 should have enough space for extensions
#[cfg(any(feature = "_cdd_2_2_1", feature = "_cdd_1_3_1_1"))]
macro_rules! path_delta_time_to_millis {
    ($t:ty) => {
        impl $t {
            const ETSI_TO_MS_FACTOR: u32 = 10; // unit: 10 milliseconds

            /// convert ETSI PathDeltaTime to milliseconds
            #[must_use]
            pub fn as_millis(&self) -> u32 {
                let etsi_val: i64 = (&self.0).try_into().unwrap_or_default();

                #[allow(clippy::cast_possible_truncation)]
                let etsi_val = etsi_val as u32;
                etsi_val * Self::ETSI_TO_MS_FACTOR
            }

            /// create ETSI PathDeltaTime from milliseconds
            ///
            /// # Errors
            /// human-readable string when input value is out of bounds
            pub fn from_millis(value: u32) -> Result<Self, alloc::string::String> {
                use rasn::AsnType;

                #[allow(clippy::cast_possible_truncation)]
                let etsi_val = value / Self::ETSI_TO_MS_FACTOR;

                if let Some(constraints) = Self::CONSTRAINTS.value() {
                    if !constraints.constraint.in_bound(&etsi_val) {
                        return Err(alloc::format!("Value out of bounds"));
                    }
                }

                Ok(Self(etsi_val.into()))
            }
        }
    };
}

#[cfg(feature = "_cdd_1_3_1_1")]
path_delta_time_to_millis!(cdd_1_3_1_1::its_container::PathDeltaTime);
#[cfg(feature = "_cdd_2_2_1")]
path_delta_time_to_millis!(cdd_2_2_1::etsi_its_cdd::PathDeltaTime);

// MinuteOfTheYear: unit minute, 527040 for invalid
#[cfg(feature = "_dsrc_2_2_1")]
impl dsrc_2_2_1::etsi_its_dsrc::MinuteOfTheYear {
    /// create ETSI MinuteOfTheYear with "invalid" value
    pub fn invalid() -> Self {
        Self(527040)
    }

    /// determines if the ETSI value is special "invalid" value
    pub fn is_invalid(&self) -> bool {
        self.0 == 527040
    }
}

// MsgCount 0..127
#[cfg(feature = "_dsrc_2_2_1")]
impl crate::standards::dsrc_2_2_1::etsi_its_dsrc::MsgCount {
    pub fn increment(&self) -> Self {
        Self((self.0 + 1) % 128)
    }
}
#[cfg(feature = "_dsrc_2_2_1")]
impl From<u8> for dsrc_2_2_1::etsi_its_dsrc::MsgCount {
    fn from(value: u8) -> Self {
        Self(value % 128)
    }
}

// RequestID 0..255
#[cfg(feature = "_dsrc_2_2_1")]
impl crate::standards::dsrc_2_2_1::etsi_its_dsrc::RequestID {
    pub fn increment(&self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}
#[cfg(feature = "_dsrc_2_2_1")]
impl From<u8> for dsrc_2_2_1::etsi_its_dsrc::RequestID {
    // for convenience and interface unification only
    fn from(value: u8) -> Self {
        Self(value)
    }
}

// convenience getters

#[cfg(feature = "_dsrc_2_2_1")]
impl dsrc_2_2_1::etsi_its_dsrc::SpeedLimitList {
    /// Extracts a certain speed limit in m/s, if existing
    pub fn get_speed_limit_mps(
        &self,
        limit_type: dsrc_2_2_1::etsi_its_dsrc::SpeedLimitType,
    ) -> Option<f32> {
        self.0.iter().find_map(|item| {
            if item.r_type == limit_type {
                Some(item.speed.as_mps())
            } else {
                None
            }
        })
    }
}

#[cfg(feature = "_cdd_2_2_1")]
impl cdd_2_2_1::etsi_its_cdd::CauseCodeChoice {
    /// Converts a Cause Code to an integer tuple of cause code and sub cause code ID
    pub fn to_u8_tuple(&self) -> (u8, u8) {
        match self {
            Self::reserved0(scc) => (0, scc.0),
            Self::trafficCondition1(scc) => (1, scc.0),
            Self::accident2(scc) => (2, scc.0),
            Self::roadworks3(scc) => (3, scc.0),
            Self::reserved4(scc) => (4, scc.0),
            Self::impassability5(scc) => (5, scc.0),
            Self::adverseWeatherCondition_Adhesion6(scc) => (6, scc.0),
            Self::aquaplaning7(scc) => (7, scc.0),
            Self::reserved8(scc) => (8, scc.0),
            Self::hazardousLocation_SurfaceCondition9(scc) => (9, scc.0),
            Self::hazardousLocation_ObstacleOnTheRoad10(scc) => (10, scc.0),
            Self::hazardousLocation_AnimalOnTheRoad11(scc) => (11, scc.0),
            Self::humanPresenceOnTheRoad12(scc) => (12, scc.0),
            Self::reserved13(scc) => (13, scc.0),
            Self::wrongWayDriving14(scc) => (14, scc.0),
            Self::rescueAndRecoveryWorkInProgress15(scc) => (15, scc.0),
            Self::reserved16(scc) => (16, scc.0),
            Self::adverseWeatherCondition_ExtremeWeatherCondition17(scc) => (17, scc.0),
            Self::adverseWeatherCondition_Visibility18(scc) => (18, scc.0),
            Self::adverseWeatherCondition_Precipitation19(scc) => (19, scc.0),
            Self::violence20(scc) => (20, scc.0),
            Self::reserved21(scc) => (21, scc.0),
            Self::reserved22(scc) => (22, scc.0),
            Self::reserved23(scc) => (23, scc.0),
            Self::reserved24(scc) => (24, scc.0),
            Self::reserved25(scc) => (25, scc.0),
            Self::slowVehicle26(scc) => (26, scc.0),
            Self::dangerousEndOfQueue27(scc) => (27, scc.0),
            Self::publicTransportVehicleApproaching28(scc) => (28, scc.0),
            Self::reserved29(scc) => (29, scc.0),
            Self::reserved30(scc) => (30, scc.0),
            Self::reserved31(scc) => (31, scc.0),
            Self::reserved32(scc) => (32, scc.0),
            Self::reserved33(scc) => (33, scc.0),
            Self::reserved34(scc) => (34, scc.0),
            Self::reserved35(scc) => (35, scc.0),
            Self::reserved36(scc) => (36, scc.0),
            Self::reserved37(scc) => (37, scc.0),
            Self::reserved38(scc) => (38, scc.0),
            Self::reserved39(scc) => (39, scc.0),
            Self::reserved40(scc) => (40, scc.0),
            Self::reserved41(scc) => (41, scc.0),
            Self::reserved42(scc) => (42, scc.0),
            Self::reserved43(scc) => (43, scc.0),
            Self::reserved44(scc) => (44, scc.0),
            Self::reserved45(scc) => (45, scc.0),
            Self::reserved46(scc) => (46, scc.0),
            Self::reserved47(scc) => (47, scc.0),
            Self::reserved48(scc) => (48, scc.0),
            Self::reserved49(scc) => (49, scc.0),
            Self::reserved50(scc) => (50, scc.0),
            Self::reserved51(scc) => (51, scc.0),
            Self::reserved52(scc) => (52, scc.0),
            Self::reserved53(scc) => (53, scc.0),
            Self::reserved54(scc) => (54, scc.0),
            Self::reserved55(scc) => (55, scc.0),
            Self::reserved56(scc) => (56, scc.0),
            Self::reserved57(scc) => (57, scc.0),
            Self::reserved58(scc) => (58, scc.0),
            Self::reserved59(scc) => (59, scc.0),
            Self::reserved60(scc) => (60, scc.0),
            Self::reserved61(scc) => (61, scc.0),
            Self::reserved62(scc) => (62, scc.0),
            Self::reserved63(scc) => (63, scc.0),
            Self::reserved64(scc) => (64, scc.0),
            Self::reserved65(scc) => (65, scc.0),
            Self::reserved66(scc) => (66, scc.0),
            Self::reserved67(scc) => (67, scc.0),
            Self::reserved68(scc) => (68, scc.0),
            Self::reserved69(scc) => (69, scc.0),
            Self::reserved70(scc) => (70, scc.0),
            Self::reserved71(scc) => (71, scc.0),
            Self::reserved72(scc) => (72, scc.0),
            Self::reserved73(scc) => (73, scc.0),
            Self::reserved74(scc) => (74, scc.0),
            Self::reserved75(scc) => (75, scc.0),
            Self::reserved76(scc) => (76, scc.0),
            Self::reserved77(scc) => (77, scc.0),
            Self::reserved78(scc) => (78, scc.0),
            Self::reserved79(scc) => (79, scc.0),
            Self::reserved80(scc) => (80, scc.0),
            Self::reserved81(scc) => (81, scc.0),
            Self::reserved82(scc) => (82, scc.0),
            Self::reserved83(scc) => (83, scc.0),
            Self::reserved84(scc) => (84, scc.0),
            Self::reserved85(scc) => (85, scc.0),
            Self::reserved86(scc) => (86, scc.0),
            Self::reserved87(scc) => (87, scc.0),
            Self::reserved88(scc) => (88, scc.0),
            Self::reserved89(scc) => (89, scc.0),
            Self::reserved90(scc) => (90, scc.0),
            Self::vehicleBreakdown91(scc) => (91, scc.0),
            Self::postCrash92(scc) => (92, scc.0),
            Self::humanProblem93(scc) => (93, scc.0),
            Self::stationaryVehicle94(scc) => (94, scc.0),
            Self::emergencyVehicleApproaching95(scc) => (95, scc.0),
            Self::hazardousLocation_DangerousCurve96(scc) => (96, scc.0),
            Self::collisionRisk97(scc) => (97, scc.0),
            Self::signalViolation98(scc) => (98, scc.0),
            Self::dangerousSituation99(scc) => (99, scc.0),
            Self::railwayLevelCrossing100(scc) => (100, scc.0),
            Self::reserved101(scc) => (101, scc.0),
            Self::reserved102(scc) => (102, scc.0),
            Self::reserved103(scc) => (103, scc.0),
            Self::reserved104(scc) => (104, scc.0),
            Self::reserved105(scc) => (105, scc.0),
            Self::reserved106(scc) => (106, scc.0),
            Self::reserved107(scc) => (107, scc.0),
            Self::reserved108(scc) => (108, scc.0),
            Self::reserved109(scc) => (109, scc.0),
            Self::reserved110(scc) => (110, scc.0),
            Self::reserved111(scc) => (111, scc.0),
            Self::reserved112(scc) => (112, scc.0),
            Self::reserved113(scc) => (113, scc.0),
            Self::reserved114(scc) => (114, scc.0),
            Self::reserved115(scc) => (115, scc.0),
            Self::reserved116(scc) => (116, scc.0),
            Self::reserved117(scc) => (117, scc.0),
            Self::reserved118(scc) => (118, scc.0),
            Self::reserved119(scc) => (119, scc.0),
            Self::reserved120(scc) => (120, scc.0),
            Self::reserved121(scc) => (121, scc.0),
            Self::reserved122(scc) => (122, scc.0),
            Self::reserved123(scc) => (123, scc.0),
            Self::reserved124(scc) => (124, scc.0),
            Self::reserved125(scc) => (125, scc.0),
            Self::reserved126(scc) => (126, scc.0),
            Self::reserved127(scc) => (127, scc.0),
            Self::reserved128(scc) => (128, scc.0),
        }
    }

    /// Creates CauseCodeChoice from Cause Code/ Sub Cause Code Tuple
    ///
    /// # Errors
    /// human-readable string when input value is out of bounds
    pub fn try_from_u8_tuple(cc: u8, scc: u8) -> Result<Self, alloc::string::String> {
        match cc {
            0 => Ok(Self::reserved0(scc.into())),
            1 => Ok(Self::trafficCondition1(scc.into())),
            2 => Ok(Self::accident2(scc.into())),
            3 => Ok(Self::roadworks3(scc.into())),
            4 => Ok(Self::reserved4(scc.into())),
            5 => Ok(Self::impassability5(scc.into())),
            6 => Ok(Self::adverseWeatherCondition_Adhesion6(scc.into())),
            7 => Ok(Self::aquaplaning7(scc.into())),
            8 => Ok(Self::reserved8(scc.into())),
            9 => Ok(Self::hazardousLocation_SurfaceCondition9(scc.into())),
            10 => Ok(Self::hazardousLocation_ObstacleOnTheRoad10(scc.into())),
            11 => Ok(Self::hazardousLocation_AnimalOnTheRoad11(scc.into())),
            12 => Ok(Self::humanPresenceOnTheRoad12(scc.into())),
            13 => Ok(Self::reserved13(scc.into())),
            14 => Ok(Self::wrongWayDriving14(scc.into())),
            15 => Ok(Self::rescueAndRecoveryWorkInProgress15(scc.into())),
            16 => Ok(Self::reserved16(scc.into())),
            17 => Ok(Self::adverseWeatherCondition_ExtremeWeatherCondition17(
                scc.into(),
            )),
            18 => Ok(Self::adverseWeatherCondition_Visibility18(scc.into())),
            19 => Ok(Self::adverseWeatherCondition_Precipitation19(scc.into())),
            20 => Ok(Self::violence20(scc.into())),
            21 => Ok(Self::reserved21(scc.into())),
            22 => Ok(Self::reserved22(scc.into())),
            23 => Ok(Self::reserved23(scc.into())),
            24 => Ok(Self::reserved24(scc.into())),
            25 => Ok(Self::reserved25(scc.into())),
            26 => Ok(Self::slowVehicle26(scc.into())),
            27 => Ok(Self::dangerousEndOfQueue27(scc.into())),
            28 => Ok(Self::publicTransportVehicleApproaching28(scc.into())),
            29 => Ok(Self::reserved29(scc.into())),
            30 => Ok(Self::reserved30(scc.into())),
            31 => Ok(Self::reserved31(scc.into())),
            32 => Ok(Self::reserved32(scc.into())),
            33 => Ok(Self::reserved33(scc.into())),
            34 => Ok(Self::reserved34(scc.into())),
            35 => Ok(Self::reserved35(scc.into())),
            36 => Ok(Self::reserved36(scc.into())),
            37 => Ok(Self::reserved37(scc.into())),
            38 => Ok(Self::reserved38(scc.into())),
            39 => Ok(Self::reserved39(scc.into())),
            40 => Ok(Self::reserved40(scc.into())),
            41 => Ok(Self::reserved41(scc.into())),
            42 => Ok(Self::reserved42(scc.into())),
            43 => Ok(Self::reserved43(scc.into())),
            44 => Ok(Self::reserved44(scc.into())),
            45 => Ok(Self::reserved45(scc.into())),
            46 => Ok(Self::reserved46(scc.into())),
            47 => Ok(Self::reserved47(scc.into())),
            48 => Ok(Self::reserved48(scc.into())),
            49 => Ok(Self::reserved49(scc.into())),
            50 => Ok(Self::reserved50(scc.into())),
            51 => Ok(Self::reserved51(scc.into())),
            52 => Ok(Self::reserved52(scc.into())),
            53 => Ok(Self::reserved53(scc.into())),
            54 => Ok(Self::reserved54(scc.into())),
            55 => Ok(Self::reserved55(scc.into())),
            56 => Ok(Self::reserved56(scc.into())),
            57 => Ok(Self::reserved57(scc.into())),
            58 => Ok(Self::reserved58(scc.into())),
            59 => Ok(Self::reserved59(scc.into())),
            60 => Ok(Self::reserved60(scc.into())),
            61 => Ok(Self::reserved61(scc.into())),
            62 => Ok(Self::reserved62(scc.into())),
            63 => Ok(Self::reserved63(scc.into())),
            64 => Ok(Self::reserved64(scc.into())),
            65 => Ok(Self::reserved65(scc.into())),
            66 => Ok(Self::reserved66(scc.into())),
            67 => Ok(Self::reserved67(scc.into())),
            68 => Ok(Self::reserved68(scc.into())),
            69 => Ok(Self::reserved69(scc.into())),
            70 => Ok(Self::reserved70(scc.into())),
            71 => Ok(Self::reserved71(scc.into())),
            72 => Ok(Self::reserved72(scc.into())),
            73 => Ok(Self::reserved73(scc.into())),
            74 => Ok(Self::reserved74(scc.into())),
            75 => Ok(Self::reserved75(scc.into())),
            76 => Ok(Self::reserved76(scc.into())),
            77 => Ok(Self::reserved77(scc.into())),
            78 => Ok(Self::reserved78(scc.into())),
            79 => Ok(Self::reserved79(scc.into())),
            80 => Ok(Self::reserved80(scc.into())),
            81 => Ok(Self::reserved81(scc.into())),
            82 => Ok(Self::reserved82(scc.into())),
            83 => Ok(Self::reserved83(scc.into())),
            84 => Ok(Self::reserved84(scc.into())),
            85 => Ok(Self::reserved85(scc.into())),
            86 => Ok(Self::reserved86(scc.into())),
            87 => Ok(Self::reserved87(scc.into())),
            88 => Ok(Self::reserved88(scc.into())),
            89 => Ok(Self::reserved89(scc.into())),
            90 => Ok(Self::reserved90(scc.into())),
            91 => Ok(Self::vehicleBreakdown91(scc.into())),
            92 => Ok(Self::postCrash92(scc.into())),
            93 => Ok(Self::humanProblem93(scc.into())),
            94 => Ok(Self::stationaryVehicle94(scc.into())),
            95 => Ok(Self::emergencyVehicleApproaching95(scc.into())),
            96 => Ok(Self::hazardousLocation_DangerousCurve96(scc.into())),
            97 => Ok(Self::collisionRisk97(scc.into())),
            98 => Ok(Self::signalViolation98(scc.into())),
            99 => Ok(Self::dangerousSituation99(scc.into())),
            100 => Ok(Self::railwayLevelCrossing100(scc.into())),
            101 => Ok(Self::reserved101(scc.into())),
            102 => Ok(Self::reserved102(scc.into())),
            103 => Ok(Self::reserved103(scc.into())),
            104 => Ok(Self::reserved104(scc.into())),
            105 => Ok(Self::reserved105(scc.into())),
            106 => Ok(Self::reserved106(scc.into())),
            107 => Ok(Self::reserved107(scc.into())),
            108 => Ok(Self::reserved108(scc.into())),
            109 => Ok(Self::reserved109(scc.into())),
            110 => Ok(Self::reserved110(scc.into())),
            111 => Ok(Self::reserved111(scc.into())),
            112 => Ok(Self::reserved112(scc.into())),
            113 => Ok(Self::reserved113(scc.into())),
            114 => Ok(Self::reserved114(scc.into())),
            115 => Ok(Self::reserved115(scc.into())),
            116 => Ok(Self::reserved116(scc.into())),
            117 => Ok(Self::reserved117(scc.into())),
            118 => Ok(Self::reserved118(scc.into())),
            119 => Ok(Self::reserved119(scc.into())),
            120 => Ok(Self::reserved120(scc.into())),
            121 => Ok(Self::reserved121(scc.into())),
            122 => Ok(Self::reserved122(scc.into())),
            123 => Ok(Self::reserved123(scc.into())),
            124 => Ok(Self::reserved124(scc.into())),
            125 => Ok(Self::reserved125(scc.into())),
            126 => Ok(Self::reserved126(scc.into())),
            127 => Ok(Self::reserved127(scc.into())),
            128 => Ok(Self::reserved128(scc.into())),
            _ => Err(alloc::format!("Cause code value out of range: {cc} > 128")),
        }
    }
}

#[cfg(feature = "_cdd_2_2_1")]
macro_rules! scc_conv {
    ($etsi:ty) => {
        impl From<u8> for $etsi {
            fn from(value: u8) -> Self {
                Self(value)
            }
        }
    };
}
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::SubCauseCodeType);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::TrafficConditionSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::AccidentSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::RoadworksSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::ImpassabilitySubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::AdverseWeatherConditionAdhesionSubCauseCode);
// Note: aquaplaning7 uses generic `SubCauseCodeType` currently (already added above)
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::HazardousLocationSurfaceConditionSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::HazardousLocationObstacleOnTheRoadSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::HazardousLocationAnimalOnTheRoadSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::HumanPresenceOnTheRoadSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::WrongWayDrivingSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::RescueAndRecoveryWorkInProgressSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::AdverseWeatherConditionExtremeWeatherConditionSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::AdverseWeatherConditionVisibilitySubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::AdverseWeatherConditionPrecipitationSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::SlowVehicleSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::DangerousEndOfQueueSubCauseCode);
// Note: publicTransportVehicleApproaching28 uses generic `SubCauseCodeType` currently (already added above)
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::VehicleBreakdownSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::PostCrashSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::HumanProblemSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::StationaryVehicleSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::EmergencyVehicleApproachingSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::HazardousLocationDangerousCurveSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::CollisionRiskSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::SignalViolationSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::DangerousSituationSubCauseCode);
#[cfg(feature = "_cdd_2_2_1")]
scc_conv!(cdd_2_2_1::etsi_its_cdd::RailwayLevelCrossingSubCauseCode);
