use windows::{
    Win32::{
        Foundation::{HMODULE, HWND},
        Graphics::{
            Direct2D::{Common::*, *},
            Direct3D::*,
            Direct3D11::*,
            DirectWrite::*,
            Dxgi::{Common::*, *},
        },
    },
    core::{Result, w},
};
pub struct Canvas {
    pub warp: bool,
    factory: ID2D1Factory,
    swap: IDXGISwapChain,
    target: ID2D1RenderTarget,
    fonts: IDWriteFactory,
}
fn color(rgb: u32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (rgb >> 16) as f32 / 255.,
        g: ((rgb >> 8) & 255) as f32 / 255.,
        b: (rgb & 255) as f32 / 255.,
        a: 1.,
    }
}
impl Canvas {
    pub fn new(hwnd: HWND, dpi: f32, force_warp: bool) -> Result<Self> {
        if force_warp {
            return Self::create(hwnd, dpi, D3D_DRIVER_TYPE_WARP);
        }
        Self::create(hwnd, dpi, D3D_DRIVER_TYPE_HARDWARE)
            .or_else(|_| Self::create(hwnd, dpi, D3D_DRIVER_TYPE_WARP))
    }
    fn create(hwnd: HWND, dpi: f32, driver: D3D_DRIVER_TYPE) -> Result<Self> {
        let mut chain = None;
        let desc = DXGI_SWAP_CHAIN_DESC {
            BufferDesc: DXGI_MODE_DESC {
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                ..Default::default()
            },
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 1,
            OutputWindow: hwnd,
            Windowed: true.into(),
            ..Default::default()
        };
        unsafe {
            D3D11CreateDeviceAndSwapChain(
                None,
                driver,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&desc),
                Some(&mut chain),
                None,
                None,
                None,
            )?;
            let swap = chain.unwrap();
            let surface: IDXGISurface = swap.GetBuffer(0)?;
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let target = factory.CreateDxgiSurfaceRenderTarget(
                &surface,
                &D2D1_RENDER_TARGET_PROPERTIES {
                    dpiX: dpi,
                    dpiY: dpi,
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: desc.BufferDesc.Format,
                        alphaMode: D2D1_ALPHA_MODE_IGNORE,
                    },
                    ..Default::default()
                },
            )?;
            Ok(Self {
                warp: driver == D3D_DRIVER_TYPE_WARP,
                factory,
                swap,
                target,
                fonts: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?,
            })
        }
    }
    pub fn draw(
        &self,
        bg: u32,
        labels: &[(i32, i32, i32, u32, String)],
        zh: bool,
        page: usize,
        t: f32,
    ) -> Result<()> {
        unsafe {
            self.target.BeginDraw();
            self.target.Clear(Some(&color(bg)));
            if page == 0 || page == 3 {
                self.mark(if page == 0 { 64. } else { 380. }, t)?
            }
            for (x, y, size, c, text) in labels {
                let fmt = self.fonts.CreateTextFormat(
                    if zh {
                        w!("Microsoft YaHei UI")
                    } else {
                        w!("Segoe UI Variable")
                    },
                    None,
                    if *size >= 15 {
                        DWRITE_FONT_WEIGHT_SEMI_BOLD
                    } else {
                        DWRITE_FONT_WEIGHT_NORMAL
                    },
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    *size as f32,
                    w!(""),
                )?;
                let brush = self.target.CreateSolidColorBrush(&color(*c), None)?;
                if *size == 26 {
                    brush.SetOpacity(ease((t - 700.) / 400.))
                }
                self.target.DrawText(
                    &text.encode_utf16().collect::<Vec<_>>(),
                    &fmt,
                    &D2D_RECT_F {
                        left: *x as f32,
                        top: *y as f32,
                        right: 4096.,
                        bottom: *y as f32 + 40.,
                    },
                    &brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            self.target.EndDraw(None, None)?;
            self.swap.Present(1, DXGI_PRESENT(0)).ok()
        }
    }

    fn mark(&self, y: f32, t: f32) -> Result<()> {
        use windows_numerics::Vector2;
        let point = |x: f32, v: f32| Vector2 {
            X: 24. + x * 0.64,
            Y: y + v * 0.64,
        };
        unsafe {
            let brush = self.target.CreateSolidColorBrush(&color(0x64748b), None)?;
            let illumination = 0.68 + 0.32 * ease((t - 700.) / 400.);
            for (x, top, bottom, alpha) in [
                (12., 18., 18. + 64. * ease(t / 400.), 0.35),
                (62., 82. - 64. * ease((t - 300.) / 500.), 82., 1.),
            ] {
                if top >= bottom {
                    continue;
                }
                let path = self.factory.CreatePathGeometry()?;
                let sink = path.Open()?;
                sink.BeginFigure(point(x, 18.), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLines(&[point(x + 26., 18.), point(63., 82.), point(37., 82.)]);
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                sink.Close()?;
                brush.SetOpacity(alpha * illumination);
                self.target.PushAxisAlignedClip(
                    &D2D_RECT_F {
                        left: 24.,
                        top: y + top * 0.64,
                        right: 88.,
                        bottom: y + bottom * 0.64,
                    },
                    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
                self.target.FillGeometry(&path, &brush, None);
                self.target.PopAxisAlignedClip();
                if (1000. ..1400.).contains(&t) {
                    let pct = ease((t - 1064.) / 252.);
                    let end = ease((t - 1316.) / 84.);
                    let dx = 148. * pct + 12. * end;
                    let strength = 0.52 * ease((t - 1000.) / 64.) * (1. - 0.3 * pct - 0.7 * end);
                    let stops = self.target.CreateGradientStopCollection(
                        &[0., 0.5, 1.].map(|position| D2D1_GRADIENT_STOP {
                            position,
                            color: D2D1_COLOR_F {
                                a: if position == 0.5 { strength } else { 0. },
                                ..color(0xcbd5e1)
                            },
                        }),
                        D2D1_GAMMA_2_2,
                        D2D1_EXTEND_MODE_CLAMP,
                    )?;
                    let glow = self.target.CreateLinearGradientBrush(
                        &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                            startPoint: point(dx - 40., 10.),
                            endPoint: point(dx - 7.63, 17.28),
                        },
                        None,
                        &stops,
                    )?;
                    self.target.FillGeometry(&path, &glow, None);
                }
            }
        }
        Ok(())
    }
}
// CSS ease-out uses cubic-bezier(0,0,0.58,1)
fn ease(x: f32) -> f32 {
    if !(0. ..1.).contains(&x) || x == 0. {
        return x.clamp(0., 1.);
    }
    let (mut a, mut b) = (0., 1.);
    for _ in 0..12 {
        let u = (a + b) * 0.5;
        if u * u * (1.74 - 0.74 * u) < x {
            a = u
        } else {
            b = u
        }
    }
    b * b * (3. - 2. * b)
}
