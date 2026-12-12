//! The wavelet base type and its coefficient sets
//! (C# `Wavelet` abstract class and subclasses).

use std::fmt;

/// Errors produced by the wavelet transforms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaveletError {
    /// The given array length is not 2^p (C# `ArgumentException`).
    NotPowerOfTwo,
    /// The given level is out of range for the array (C#
    /// `ArgumentOutOfRangeException`).
    InvalidLevel,
    /// The supported number for decomposition is smaller than one (C#
    /// `ArgumentException`).
    DecomposeTooSmall,
}

impl fmt::Display for WaveletError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WaveletError::NotPowerOfTwo => write!(
                f,
                "given array length is not 2^p; use AncientEgyptianDecomposition for other lengths"
            ),
            WaveletError::InvalidLevel => write!(f, "given level is out of range for given array"),
            WaveletError::DecomposeTooSmall => {
                write!(
                    f,
                    "the supported number for decomposition is smaller than one"
                )
            }
        }
    }
}

impl std::error::Error for WaveletError {}

/// A wavelet keeping the scaling and wavelet filter coefficients and the
/// forward/reverse single-step transforms.
///
/// The C# original models wavelets as a class hierarchy (`Haar1`,
/// `Coiflet5`, ...); the Rust port builds one [`Wavelet`] value per wavelet
/// through the constructors below.
#[derive(Debug, Clone, PartialEq)]
pub struct Wavelet {
    /// The wavelet name.
    pub name: String,
    /// Minimal wavelength of a signal that can be transformed.
    pub transform_wavelength: usize,
    /// Wavelength of the mother wavelet and its scaling function.
    mother_wavelength: usize,
    scaling_de_com: Vec<f64>,
    wavelet_de_com: Vec<f64>,
    scaling_re_con: Vec<f64>,
    wavelet_re_con: Vec<f64>,
}

impl Wavelet {
    /// Alfred Haar's orthonormal wavelet (C# `Haar1`).
    pub fn haar1() -> Self {
        let sqrt2 = 2.0f64.sqrt();
        let scaling_de_com = vec![1.0 / sqrt2, 1.0 / sqrt2];
        let wavelet_de_com = vec![scaling_de_com[1], -scaling_de_com[0]];
        Self {
            name: "Haar".to_string(),
            transform_wavelength: 2,
            mother_wavelength: 2,
            scaling_de_com: scaling_de_com.clone(),
            wavelet_de_com: wavelet_de_com.clone(),
            scaling_re_con: scaling_de_com,
            wavelet_re_con: wavelet_de_com,
        }
    }

    /// Ingrid Daubechies' orthonormal Coiflet wavelet of 30 coefficients
    /// (C# `Coiflet5`).
    pub fn coiflet5() -> Self {
        let mut wavelet = Self {
            name: "Coiflet 5".to_string(),
            transform_wavelength: 2,
            mother_wavelength: 30,
            scaling_de_com: vec![
                -9.517657273819165e-08,
                -1.6744288576823017e-07,
                2.0637618513646814e-06,
                3.7346551751414047e-06,
                -2.1315026809955787e-05,
                -4.134043227251251e-05,
                0.00014054114970203437,
                0.00030225958181306315,
                -0.0006381313430451114,
                -0.0016628637020130838,
                0.0024333732126576722,
                0.006764185448053083,
                -0.009164231162481846,
                -0.01976177894257264,
                0.03268357426711183,
                0.0412892087501817,
                -0.10557420870333893,
                -0.06203596396290357,
                0.4379916261718371,
                0.7742896036529562,
                0.4215662066908515,
                -0.05204316317624377,
                -0.09192001055969624,
                0.02816802897093635,
                0.023408156785839195,
                -0.010131117519849788,
                -0.004159358781386048,
                0.0021782363581090178,
                0.00035858968789573785,
                -0.00021208083980379827,
            ],
            wavelet_de_com: Vec::new(),
            scaling_re_con: Vec::new(),
            wavelet_re_con: Vec::new(),
        };
        wavelet.build_orthonormal_space();
        wavelet
    }

    /// Biorthogonal wavelet of type 6.8 — six vanishing moments in the
    /// wavelet function and eight in the scaling function (C#
    /// `BiOrthogonal68`).
    pub fn bi_orthogonal68() -> Self {
        let mut wavelet = Self {
            name: "BiOrthogonal 6/8".to_string(),
            transform_wavelength: 2,
            mother_wavelength: 18,
            scaling_de_com: vec![
                0.0,
                0.0019088317364812906,
                -0.0019142861290887667,
                -0.016990639867602342,
                0.01193456527972926,
                0.04973290349094079,
                -0.07726317316720414,
                -0.09405920349573646,
                0.4207962846098268,
                0.8259229974584023,
                0.4207962846098268,
                -0.09405920349573646,
                -0.07726317316720414,
                0.04973290349094079,
                0.01193456527972926,
                -0.016990639867602342,
                -0.0019142861290887667,
                0.0019088317364812906,
            ],
            wavelet_de_com: vec![
                0.0,
                0.0,
                0.0,
                0.014426282505624435,
                -0.014467504896790148,
                -0.07872200106262882,
                0.04036797903033992,
                0.41784910915027457,
                -0.7589077294536541,
                0.41784910915027457,
                0.04036797903033992,
                -0.07872200106262882,
                -0.014467504896790148,
                0.014426282505624435,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
            scaling_re_con: Vec::new(),
            wavelet_re_con: Vec::new(),
        };
        wavelet.build_bi_orthonormal_space();
        wavelet
    }

    /// Discrete Mayer (FIR approximation) filter: symmetric, orthonormal
    /// (C# `DiscreteMayer`).
    pub fn discrete_mayer() -> Self {
        let mut wavelet = Self {
            name: "Discrete Mayer".to_string(),
            transform_wavelength: 2,
            mother_wavelength: 62,
            scaling_de_com: vec![
                0.0,
                -1.009999956941423e-12,
                8.519459636796214e-09,
                -1.111944952595278e-08,
                -1.0798819539621958e-08,
                6.066975741351135e-08,
                -1.0866516536735883e-07,
                8.200680650386481e-08,
                1.1783004497663934e-07,
                -5.506340565252278e-07,
                1.1307947017916706e-06,
                -1.489549216497156e-06,
                7.367572885903746e-07,
                3.20544191334478e-06,
                -1.6312699734552807e-05,
                6.554305930575149e-05,
                -0.0006011502343516092,
                -0.002704672124643725,
                0.002202534100911002,
                0.006045814097323304,
                -0.006387718318497156,
                -0.011061496392513451,
                0.015270015130934803,
                0.017423434103729693,
                -0.03213079399021176,
                -0.024348745906078023,
                0.0637390243228016,
                0.030655091960824263,
                -0.13284520043622938,
                -0.035087555656258346,
                0.44459300275757724,
                0.7445855923188063,
                0.44459300275757724,
                -0.035087555656258346,
                -0.13284520043622938,
                0.030655091960824263,
                0.0637390243228016,
                -0.024348745906078023,
                -0.03213079399021176,
                0.017423434103729693,
                0.015270015130934803,
                -0.011061496392513451,
                -0.006387718318497156,
                0.006045814097323304,
                0.002202534100911002,
                -0.002704672124643725,
                -0.0006011502343516092,
                6.554305930575149e-05,
                -1.6312699734552807e-05,
                3.20544191334478e-06,
                7.367572885903746e-07,
                -1.489549216497156e-06,
                1.1307947017916706e-06,
                -5.506340565252278e-07,
                1.1783004497663934e-07,
                8.200680650386481e-08,
                -1.0866516536735883e-07,
                6.066975741351135e-08,
                -1.0798819539621958e-08,
                -1.111944952595278e-08,
                8.519459636796214e-09,
                -1.009999956941423e-12,
            ],
            wavelet_de_com: Vec::new(),
            scaling_re_con: Vec::new(),
            wavelet_re_con: Vec::new(),
        };
        wavelet.build_orthonormal_space();
        wavelet
    }

    /// Legendre's orthonormal wavelet of six coefficients, normed by the
    /// euclidean norm (C# `Legendre3`).
    pub fn legendre3() -> Self {
        let mut scaling_de_com = vec![
            -63.0 / 128.0,
            -35.0 / 128.0,
            -30.0 / 128.0,
            -30.0 / 128.0,
            -35.0 / 128.0,
            -63.0 / 128.0,
        ];
        let sqrt02 = 2.0f64.sqrt();
        for value in &mut scaling_de_com {
            *value /= sqrt02;
        }

        let mut wavelet = Self {
            name: "Legendre 3".to_string(),
            transform_wavelength: 2,
            mother_wavelength: 6,
            scaling_de_com,
            wavelet_de_com: Vec::new(),
            scaling_re_con: Vec::new(),
            wavelet_re_con: Vec::new(),
        };
        wavelet.build_orthonormal_space();
        wavelet
    }

    /// Builds the wavelet (high pass) decomposition coefficients from the
    /// scaling (low pass) coefficients and copies both to the reconstruction
    /// filters, as required for orthonormal wavelets (C#
    /// `BuildOrthonormalSpace`).
    fn build_orthonormal_space(&mut self) {
        self.wavelet_de_com = (0..self.mother_wavelength)
            .map(|i| {
                if i % 2 == 0 {
                    self.scaling_de_com[self.mother_wavelength - 1 - i]
                } else {
                    -self.scaling_de_com[self.mother_wavelength - 1 - i]
                }
            })
            .collect();
        self.scaling_re_con = self.scaling_de_com.clone();
        self.wavelet_re_con = self.wavelet_de_com.clone();
    }

    /// Builds the reconstruction filters from the decomposition filters of a
    /// biorthogonal wavelet (C# `BuildBiOrthonormalSpace`).
    fn build_bi_orthonormal_space(&mut self) {
        self.scaling_re_con = vec![0.0; self.mother_wavelength];
        self.wavelet_re_con = vec![0.0; self.mother_wavelength];
        for i in 0..self.mother_wavelength {
            if i % 2 == 0 {
                self.scaling_re_con[i] = -self.wavelet_de_com[i];
                self.wavelet_re_con[i] = -self.scaling_de_com[i];
            } else {
                self.scaling_re_con[i] = self.wavelet_de_com[i];
                self.wavelet_re_con[i] = self.scaling_de_com[i];
            }
        }
    }

    /// Performs one forward transform step on the first `arr_time_length`
    /// elements. Output pattern: { scaling coefficients | wavelet
    /// coefficients }.
    pub fn forward(&self, arr_time: &[f64], arr_time_length: usize) -> Vec<f64> {
        let mut arr_hilb = vec![0.0; arr_time_length];

        let h = arr_hilb.len() >> 1;
        for i in 0..h {
            arr_hilb[i] = 0.0;
            arr_hilb[i + h] = 0.0;

            for j in 0..self.mother_wavelength {
                let mut k = (i << 1) + j;
                while k >= arr_hilb.len() {
                    k -= arr_hilb.len();
                }

                arr_hilb[i] += arr_time[k] * self.scaling_de_com[j];
                arr_hilb[i + h] += arr_time[k] * self.wavelet_de_com[j];
            }
        }

        arr_hilb
    }

    /// Performs one reverse transform step on the first `arr_hilb_length`
    /// elements.
    pub fn reverse(&self, arr_hilb: &[f64], arr_hilb_length: usize) -> Vec<f64> {
        let mut arr_time = vec![0.0; arr_hilb_length];

        let h = arr_time.len() >> 1;
        for i in 0..h {
            for j in 0..self.mother_wavelength {
                let mut k = (i << 1) + j;
                while k >= arr_time.len() {
                    k -= arr_time.len();
                }

                arr_time[k] += (arr_hilb[i] * self.scaling_re_con[j])
                    + (arr_hilb[i + h] * self.wavelet_re_con[j]);
            }
        }

        arr_time
    }
}
