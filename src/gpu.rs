use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            Dxgi::{Common::*, *},
        },
    },
    core::*,
};
pub struct Gpu {
    device: ID3D11Device,
    queue: ID3D11DeviceContext,
    chain: IDXGISwapChain,
    target: Option<ID3D11RenderTargetView>,
    renderer: egui_directx11::Renderer,
    universe: crate::universe::Universe,
    pub software: bool,
    size: (u32, u32),
}
impl Gpu {
    pub fn create(hwnd: HWND, force: bool) -> Result<Self> {
        if !force && let Ok(gpu) = Self::init(hwnd, false) {
            return Ok(gpu);
        }
        Self::init(hwnd, true)
    }
    fn init(hwnd: HWND, software: bool) -> Result<Self> {
        let mut device = None;
        let mut queue = None;
        let mut chain = None;
        let desc = DXGI_SWAP_CHAIN_DESC {
            BufferDesc: DXGI_MODE_DESC {
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                ..Default::default()
            },
            OutputWindow: hwnd,
            Windowed: true.into(),
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            ..Default::default()
        };
        unsafe {
            D3D11CreateDeviceAndSwapChain(
                None,
                if software {
                    D3D_DRIVER_TYPE_WARP
                } else {
                    D3D_DRIVER_TYPE_HARDWARE
                },
                HMODULE::default(),
                D3D11_CREATE_DEVICE_FLAG(0),
                None,
                D3D11_SDK_VERSION,
                Some(&desc),
                Some(&mut chain),
                Some(&mut device),
                None,
                Some(&mut queue),
            )?;
            let device = device.unwrap();
            let chain = chain.unwrap();
            let factory: IDXGIFactory = chain.GetParent()?;
            factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER)?;
            let renderer = egui_directx11::Renderer::new(&device)?;
            Ok(Self {
                universe: crate::universe::Universe::new(&device)?,
                device,
                queue: queue.unwrap(),
                chain,
                renderer,
                target: None,
                software,
                size: (0, 0),
            })
        }
    }
    pub fn paint(
        &mut self,
        ctx: &egui::Context,
        size: (u32, u32),
        out: egui_directx11::RendererOutput,
        space: &crate::universe::Space,
    ) -> Result<()> {
        unsafe {
            if self.size != size {
                self.queue.ClearState();
                self.target = None;
                self.chain.ResizeBuffers(
                    0,
                    size.0,
                    size.1,
                    DXGI_FORMAT_UNKNOWN,
                    DXGI_SWAP_CHAIN_FLAG(0),
                )?;
                let buffer: ID3D11Texture2D = self.chain.GetBuffer(0)?;
                self.device
                    .CreateRenderTargetView(&buffer, None, Some(&mut self.target))?;
                self.universe.resize(&self.device, size)?;
                self.size = size;
            }
            let target = self.target.as_ref().unwrap();
            self.queue
                .ClearRenderTargetView(target, &[0.01, 0.02, 0.04, 1.]);
            self.universe
                .render(&self.queue, target, space, out.pixels_per_point);
            self.renderer.render(&self.queue, target, ctx, out)?;
            self.chain.Present(0, DXGI_PRESENT(0)).ok()
        }
    }
}
