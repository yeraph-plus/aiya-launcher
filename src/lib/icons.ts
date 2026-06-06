// Centralized icon map for the launcher.
// Each entry maps a string key to a lucide-svelte icon component.
import {
  Folder,
  Code,
  Terminal,
  FileText,
  Settings,
  Wrench,
  Search,
  PenTool,
  Globe,
  Mail,
  MessageCircle,
  Rss,
  Send,
  Share2,
  Play,
  Music,
  Video,
  Image,
  Camera,
  Headphones,
  Film,
  Briefcase,
  Calendar,
  Clock,
  BookOpen,
  Database,
  Cloud,
  Shield,
  Bookmark,
  Monitor,
  Cpu,
  HardDrive,
  Wifi,
  Power,
  Disc,
  Heart,
  Star,
  Zap,
  Gamepad2,
  ShoppingBag,
  Home,
  Key,
  Lock,
  Palette,
  Rocket,
  Package,
  type ComponentType,
} from '@lucide/svelte';

export interface IconEntry {
  key: string;
  label: string;
  component: ComponentType;
}

export const ICON_MAP: Record<string, ComponentType> = {
  folder: Folder,
  code: Code,
  terminal: Terminal,
  'file-text': FileText,
  settings: Settings,
  wrench: Wrench,
  search: Search,
  'pen-tool': PenTool,
  globe: Globe,
  mail: Mail,
  'message-circle': MessageCircle,
  rss: Rss,
  send: Send,
  'share-2': Share2,
  play: Play,
  music: Music,
  video: Video,
  image: Image,
  camera: Camera,
  headphones: Headphones,
  film: Film,
  briefcase: Briefcase,
  calendar: Calendar,
  clock: Clock,
  'book-open': BookOpen,
  database: Database,
  cloud: Cloud,
  shield: Shield,
  bookmark: Bookmark,
  monitor: Monitor,
  cpu: Cpu,
  'hard-drive': HardDrive,
  wifi: Wifi,
  power: Power,
  disc: Disc,
  heart: Heart,
  star: Star,
  zap: Zap,
  'gamepad-2': Gamepad2,
  'shopping-bag': ShoppingBag,
  home: Home,
  key: Key,
  lock: Lock,
  palette: Palette,
  rocket: Rocket,
  package: Package,
};

// Flat list for the icon picker grid
export const ICON_LIST: IconEntry[] = Object.entries(ICON_MAP).map(([key, component]) => ({
  key,
  label: key,
  component,
}));

// Determine if an icon value is a lucide icon key (not a file path)
export function isIconKey(value: string | undefined | null): boolean {
  if (!value) return false;
  return value in ICON_MAP;
}
