//! D3D11 instanced draw passes. CPU and GPU agree on camera-space XYZ, in orbital units.
use crate::art::{color, seed};
use egui::Rect;
use windows::{
    Win32::Graphics::{Direct3D::*, Direct3D11::*, Dxgi::Common::*},
    core::Result,
};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Body {
    pub center: [f32; 4],
    pub material: [f32; 4],
    pub tint: [f32; 4],
    pub fx: [f32; 4],
}
impl Body {
    pub fn world(center: [f32; 4], id: usize, k: usize, folder: bool, selected: bool) -> Self {
        let key = seed(id as u32 + 213);
        let c = color(k);
        let tilt = match k {
            0 => -0.31,
            1 => 0.17,
            2 => 0.49,
            5 => -0.61,
            _ => key * 1.1 - 0.55,
        };
        let rings = if folder && k == 0 {
            1.94
        } else if folder && k == 4 {
            1.57
        } else if folder && ((key > 0.96 && matches!(k, 3 | 5)) || (k == 7 && id % 4 == 1)) {
            1.53
        } else {
            0.
        };
        Self {
            center,
            material: [k as f32, key, rings, selected as u8 as f32],
            fx: [
                0.,
                0.,
                if folder && k == 7 {
                    (id % 4 + 1) as f32
                } else {
                    0.
                },
                if folder { 1. } else { 0. },
            ],
            tint: [
                c.r() as f32 / 255.,
                c.g() as f32 / 255.,
                c.b() as f32 / 255.,
                tilt + 0.38 * (key - 0.5),
            ],
        }
    }
}
#[repr(C)]
pub struct Constants {
    pub viewport: [f32; 4],
    pub eye: [f32; 4],
    pub focus: [f32; 4],
    pub counts: [f32; 4],
    pub transit: [f32; 4],
    pub bodies: [Body; 128],
}
pub struct Viewport {
    pub rect: Rect,
    pub data: Constants,
    pub n: u32,
    pub preview: bool,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            rect: Rect::NOTHING,
            preview: false,
            n: 0,
            data: Constants {
                viewport: [0.; 4],
                eye: [0.; 4],
                focus: [0.; 4],
                counts: [0.; 4],
                transit: [0.; 4],
                bodies: [Body::default(); 128],
            },
        }
    }
}
impl Viewport {
    pub fn push(&mut self, body: Body) {
        if self.n < 128 {
            self.data.bodies[self.n as usize] = body;
            self.n += 1
        }
    }
    pub fn configure(
        &mut self,
        r: Rect,
        unit: f32,
        seconds: f32,
        mode: usize,
        eye: [f32; 4],
        origin: egui::Pos2,
    ) {
        self.n = 0;
        self.rect = r;
        self.data.viewport = [r.width(), r.height(), unit, seconds];
        self.data.eye = eye;
        self.data.focus = [
            origin.x - r.left(),
            origin.y - r.top(),
            [22., 40., 60.][mode],
            mode as f32,
        ];
        self.data.counts = [
            [630., 3100., 340., 4.],
            [1790., 8300., 1020., 6.],
            [3400., 15200., 1850., 6.],
        ][mode];
    }
}
#[derive(Default)]
pub struct Space {
    pub map: Viewport,
    pub preview: Viewport,
}
struct Program(ID3D11VertexShader, ID3D11PixelShader);
impl Program {
    fn new(d: &ID3D11Device, vs: &[u8], ps: &[u8]) -> Result<Self> {
        let (mut vertex, mut pixel) = (None, None);
        unsafe {
            d.CreateVertexShader(vs, None, Some(&mut vertex))?;
            d.CreatePixelShader(ps, None, Some(&mut pixel))?;
        }
        Ok(Self(vertex.unwrap(), pixel.unwrap()))
    }
    fn draw(&self, q: &ID3D11DeviceContext, verts: u32, n: u32) {
        if n == 0 {
            return;
        }
        unsafe {
            q.VSSetShader(&self.0, None);
            q.PSSetShader(&self.1, None);
            q.DrawInstanced(verts, n, 0, 0)
        }
    }
}
pub struct Universe {
    sky: Program,
    stars: Program,
    journey: Program,
    body: Program,
    halo: Program,
    rings: Program,
    orbit: Program,
    field: ID3D11ShaderResourceView,
    terrain: ID3D11ShaderResourceView,
    sampler: ID3D11SamplerState,
    buffer: ID3D11Buffer,
    raster: ID3D11RasterizerState,
    blend: ID3D11BlendState,
    depth: Option<ID3D11DepthStencilView>,
    read: ID3D11DepthStencilState,
    write: ID3D11DepthStencilState,
}
impl Universe {
    pub fn new(device: &ID3D11Device) -> Result<Self> {
        macro_rules! shader {
            ($s:literal) => {
                Program::new(
                    device,
                    include_bytes!(concat!(env!("OUT_DIR"), "/vs", $s)),
                    include_bytes!(concat!(env!("OUT_DIR"), "/ps", $s)),
                )?
            };
        }
        unsafe {
            let mut texture = None;
            let desc = D3D11_TEXTURE2D_DESC {
                Width: 512,
                Height: 512,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                Usage: D3D11_USAGE_IMMUTABLE,
                ..Default::default()
            };
            let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/noise"));
            let init = D3D11_SUBRESOURCE_DATA {
                pSysMem: bytes.as_ptr().cast(),
                SysMemPitch: 2048,
                SysMemSlicePitch: 0,
            };
            device.CreateTexture2D(&desc, Some(&init), Some(&mut texture))?;
            let mut field = None;
            device.CreateShaderResourceView(&texture.unwrap(), None, Some(&mut field))?;
            let mut terrain = None;
            let mut height = None;
            let init = D3D11_SUBRESOURCE_DATA {
                pSysMem: include_bytes!(concat!(env!("OUT_DIR"), "/terrain"))
                    .as_ptr()
                    .cast(),
                SysMemPitch: 2048,
                SysMemSlicePitch: 0,
            };
            device.CreateTexture2D(&desc, Some(&init), Some(&mut height))?;
            device.CreateShaderResourceView(&height.unwrap(), None, Some(&mut terrain))?;
            let mut sampler = None;
            device.CreateSamplerState(
                &D3D11_SAMPLER_DESC {
                    Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                    AddressU: D3D11_TEXTURE_ADDRESS_WRAP,
                    AddressV: D3D11_TEXTURE_ADDRESS_WRAP,
                    AddressW: D3D11_TEXTURE_ADDRESS_WRAP,
                    ComparisonFunc: D3D11_COMPARISON_NEVER,
                    MaxAnisotropy: 1,
                    ..Default::default()
                },
                Some(&mut sampler),
            )?;
            let mut buffer = None;
            device.CreateBuffer(
                &D3D11_BUFFER_DESC {
                    ByteWidth: size_of::<Constants>() as _,
                    BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as _,
                    Usage: D3D11_USAGE_DEFAULT,
                    ..Default::default()
                },
                None,
                Some(&mut buffer),
            )?;
            let mut raster = None;
            device.CreateRasterizerState(
                &D3D11_RASTERIZER_DESC {
                    FillMode: D3D11_FILL_SOLID,
                    CullMode: D3D11_CULL_NONE,
                    DepthClipEnable: true.into(),
                    AntialiasedLineEnable: true.into(),
                    ..Default::default()
                },
                Some(&mut raster),
            )?;
            let mut blend = None;
            let mut desc = D3D11_BLEND_DESC::default();
            desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: 15,
            };
            device.CreateBlendState(&desc, Some(&mut blend))?;
            let state = |mask| -> Result<ID3D11DepthStencilState> {
                let mut ds = None;
                device.CreateDepthStencilState(
                    &D3D11_DEPTH_STENCIL_DESC {
                        DepthEnable: true.into(),
                        DepthWriteMask: mask,
                        DepthFunc: D3D11_COMPARISON_LESS_EQUAL,
                        ..Default::default()
                    },
                    Some(&mut ds),
                )?;
                Ok(ds.unwrap())
            };
            Ok(Self {
                sky: shader!("Sky"),
                stars: shader!("Stars"),
                journey: Program::new(
                    device,
                    include_bytes!(concat!(env!("OUT_DIR"), "/vsJourney")),
                    include_bytes!(concat!(env!("OUT_DIR"), "/psStars")),
                )?,
                body: shader!("Body"),
                halo: shader!("Halo"),
                rings: shader!("Ring"),
                orbit: shader!("Orbit"),
                field: field.unwrap(),
                terrain: terrain.unwrap(),
                sampler: sampler.unwrap(),
                buffer: buffer.unwrap(),
                raster: raster.unwrap(),
                blend: blend.unwrap(),
                depth: None,
                read: state(D3D11_DEPTH_WRITE_MASK_ZERO)?,
                write: state(D3D11_DEPTH_WRITE_MASK_ALL)?,
            })
        }
    }
    pub fn resize(&mut self, device: &ID3D11Device, size: (u32, u32)) -> Result<()> {
        let mut tex = None;
        unsafe {
            device.CreateTexture2D(
                &D3D11_TEXTURE2D_DESC {
                    Width: size.0,
                    Height: size.1,
                    Format: DXGI_FORMAT_D24_UNORM_S8_UINT,
                    SampleDesc: DXGI_SAMPLE_DESC {
                        Count: 1,
                        Quality: 0,
                    },
                    ArraySize: 1,
                    MipLevels: 1,
                    BindFlags: D3D11_BIND_DEPTH_STENCIL.0 as _,
                    ..Default::default()
                },
                None,
                Some(&mut tex),
            )?;
            let mut depth = None;
            device.CreateDepthStencilView(&tex.unwrap(), None, Some(&mut depth))?;
            self.depth = depth;
        }
        Ok(())
    }
    pub fn render(
        &self,
        q: &ID3D11DeviceContext,
        target: &ID3D11RenderTargetView,
        space: &Space,
        ppp: f32,
    ) {
        let Some(depth) = self.depth.as_ref() else {
            return;
        };
        unsafe {
            q.ClearDepthStencilView(depth, D3D11_CLEAR_DEPTH.0 as _, 1., 0);
            q.OMSetRenderTargets(Some(&[Some(target.clone())]), depth);
            q.OMSetBlendState(&self.blend, None, u32::MAX);
            q.RSSetState(&self.raster);
            q.IASetInputLayout(None);
            q.VSSetConstantBuffers(0, Some(&[Some(self.buffer.clone())]));
            q.PSSetConstantBuffers(0, Some(&[Some(self.buffer.clone())]));
            q.PSSetShaderResources(
                0,
                Some(&[Some(self.field.clone()), Some(self.terrain.clone())]),
            );
            q.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            for frame in [&space.map, &space.preview] {
                let rect = frame.rect;
                if !rect.is_positive() {
                    continue;
                }
                if frame.preview && space.map.rect.intersects(rect) {
                    q.ClearDepthStencilView(depth, D3D11_CLEAR_DEPTH.0 as _, 1., 0);
                }
                q.RSSetViewports(Some(&[D3D11_VIEWPORT {
                    TopLeftX: rect.min.x * ppp,
                    TopLeftY: rect.min.y * ppp,
                    Width: rect.width() * ppp,
                    Height: rect.height() * ppp,
                    MinDepth: 0.,
                    MaxDepth: 1.,
                }]));
                q.UpdateSubresource(
                    &self.buffer,
                    0,
                    None,
                    (&frame.data as *const Constants).cast(),
                    0,
                    0,
                );
                q.OMSetDepthStencilState(&self.read, 0);
                q.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                let [sky, gal, small, n] = frame.data.counts;
                self.sky.draw(q, 3, 1);
                let res = frame.data.focus[2] as u32;
                q.OMSetDepthStencilState(&self.write, 0);
                self.body.draw(q, res * res * 3, frame.n);
                q.OMSetDepthStencilState(&self.read, 0);
                let intro = frame.data.eye[3];
                self.stars.draw(
                    q,
                    6,
                    if intro < 0.44 {
                        sky as u32
                    } else {
                        (sky + gal + small * n) as u32
                    },
                );
                if intro < 0.70 {
                    let samples = [1600, 4650, 6800][frame.data.focus[3] as usize];
                    self.journey.draw(q, 6, 2 * samples);
                }
                if !frame.preview {
                    self.orbit.draw(q, 192 * 6, 3);
                }

                self.halo.draw(q, 6, frame.n);
                self.rings.draw(q, 128 * 6, frame.n);
            }
            q.OMSetRenderTargets(None, None);
            q.OMSetDepthStencilState(None, 0);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout() {
        assert_eq!(size_of::<Body>(), 64);
        assert_eq!(size_of::<Constants>(), 80 + 128 * 64)
    }
    #[test]
    fn bounded_instances() {
        let mut f = Viewport::default();
        for _ in 0..500 {
            f.push(Body::default())
        }
        assert_eq!(f.n, 128);
    }
}
