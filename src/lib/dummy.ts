import type { Wallpaper, Widget } from './types';

// Step 2 dummy data: the 6 signature wallpapers. Thumbnails live in public/thumbs.
export const dummyWallpapers: Wallpaper[] = [
  {
    id: 'kala',
    name: 'Kala',
    type: 'Shader',
    originalPath: 'wallpapers/kala.wgsl',
    optimizedPath: '',
    thumbnailPath: '/thumbs/kala.svg',
    resolution: '1920x1080',
    fps: 60,
    sizeMB: 2.4,
    gpuUsage: 2,
    favorite: true,
    volume: 0,
    speed: 1.0,
    filter: 'None',
    parallax: 50
  },
  {
    id: 'hujan-kota',
    name: 'Hujan Kota',
    type: 'Shader',
    originalPath: 'wallpapers/hujan.wgsl',
    optimizedPath: '',
    thumbnailPath: '/thumbs/hujan-kota.svg',
    resolution: '1920x1080',
    fps: 60,
    sizeMB: 3.1,
    gpuUsage: 3,
    favorite: false,
    volume: 0,
    speed: 1.0,
    filter: 'None',
    parallax: 50
  },
  {
    id: 'ripples',
    name: 'Ripples',
    type: 'Shader',
    originalPath: 'wallpapers/ripples.wgsl',
    optimizedPath: '',
    thumbnailPath: '/thumbs/ripples.svg',
    resolution: '1920x1080',
    fps: 60,
    sizeMB: 2.8,
    gpuUsage: 2,
    favorite: false,
    volume: 0,
    speed: 1.0,
    filter: 'None',
    parallax: 50
  },
  {
    id: 'pasir',
    name: 'Pasir',
    type: 'Shader',
    originalPath: 'wallpapers/pasir.wgsl',
    optimizedPath: '',
    thumbnailPath: '/thumbs/pasir.svg',
    resolution: '1920x1080',
    fps: 60,
    sizeMB: 2.2,
    gpuUsage: 3,
    favorite: false,
    volume: 0,
    speed: 1.0,
    filter: 'None',
    parallax: 50
  },
  {
    id: 'api',
    name: 'Api',
    type: 'Shader',
    originalPath: 'wallpapers/api.wgsl',
    optimizedPath: '',
    thumbnailPath: '/thumbs/api.svg',
    resolution: '1920x1080',
    fps: 60,
    sizeMB: 2.6,
    gpuUsage: 2,
    favorite: false,
    volume: 0,
    speed: 1.0,
    filter: 'None',
    parallax: 50
  },
  {
    id: 'kertas',
    name: 'Kertas',
    type: 'Shader',
    originalPath: 'wallpapers/kertas.wgsl',
    optimizedPath: '',
    thumbnailPath: '/thumbs/kertas.svg',
    resolution: '1920x1080',
    fps: 60,
    sizeMB: 1.9,
    gpuUsage: 1,
    favorite: false,
    volume: 0,
    speed: 1.0,
    filter: 'None',
    parallax: 50
  }
];

// Canvas-space widget defaults (800x480 virtual canvas, scaled to the preview box).
export const defaultWidgets: Widget[] = [
  { id: 'w-clock', type: 'Clock', x: 32, y: 28, width: 200, height: 96, wallpaperId: 'all' },
  { id: 'w-date', type: 'Date', x: 32, y: 136, width: 200, height: 72, wallpaperId: 'all' },
  { id: 'w-weather', type: 'Weather', x: 32, y: 220, width: 200, height: 96, wallpaperId: 'all' },
  { id: 'w-gpu', type: 'GPUMeter', x: 536, y: 28, width: 232, height: 112, wallpaperId: 'all' },
  { id: 'w-now', type: 'NowPlaying', x: 536, y: 152, width: 232, height: 104, wallpaperId: 'all' },
  { id: 'w-todo', type: 'Todo', x: 536, y: 268, width: 232, height: 170, wallpaperId: 'all' }
];

export interface LocalGalleryItem {
  id: string;
  name: string;
  author: string;
  type: Wallpaper['type'];
  sizeMB: number;
  version: string;
  thumbnailPath: string;
  added: string;
  popularity: number;
}

export const dummyLocalGallery: LocalGalleryItem[] = [
  { id: 'lg-1', name: 'Senja Kudus', author: 'Raka', type: 'Shader', sizeMB: 2.3, version: '1.0.0', thumbnailPath: '/thumbs/pasir.svg', added: '2026-12-29', popularity: 184 },
  { id: 'lg-2', name: 'Kota Malam', author: 'Bima', type: 'Video', sizeMB: 18.4, version: '1.2.0', thumbnailPath: '/thumbs/hujan-kota.svg', added: '2026-12-24', popularity: 312 },
  { id: 'lg-3', name: 'Danau Tenang', author: 'Nadia', type: 'Shader', sizeMB: 2.7, version: '1.0.1', thumbnailPath: '/thumbs/ripples.svg', added: '2026-12-18', popularity: 97 },
  { id: 'lg-4', name: 'Kertas Angin', author: 'Sari', type: 'Shader', sizeMB: 1.6, version: '1.1.0', thumbnailPath: '/thumbs/kertas.svg', added: '2026-12-10', popularity: 141 },
  { id: 'lg-5', name: 'Bara', author: 'Dwi', type: 'Video', sizeMB: 12.9, version: '1.0.0', thumbnailPath: '/thumbs/api.svg', added: '2026-12-02', popularity: 265 }
];
