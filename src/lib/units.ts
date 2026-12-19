export interface UnitDef {
  unit: string;
  /** value_in_base = value * factor + offset */
  factor: number;
  offset?: number;
}

export interface QuantityGroup {
  id: string;
  label: string;
  units: UnitDef[];
}

export interface AxisMeta {
  quantity: string;
  name: string;
  unit: string;
}

export interface AxisLabels {
  x: AxisMeta;
  y: AxisMeta;
  z: AxisMeta;
}

export interface MapPreset {
  id: string;
  label: string;
  description: string;
  labels: AxisLabels;
}

export const QUANTITY_GROUPS: QuantityGroup[] = [
  {
    id: 'speed',
    label: '转速 / 旋转频率',
    units: [
      { unit: 'rpm', factor: 1 },
      { unit: 'rad/s', factor: 60 / (2 * Math.PI) },
      { unit: 'r/s', factor: 60 },
      { unit: 'Hz', factor: 60 },
    ],
  },
  {
    id: 'torque',
    label: '扭矩',
    units: [
      { unit: 'N·m', factor: 1 },
      { unit: 'kN·m', factor: 1000 },
      { unit: 'mN·m', factor: 0.001 },
      { unit: 'lbf·ft', factor: 1.3558179483 },
      { unit: 'kgf·m', factor: 9.80665 },
    ],
  },
  {
    id: 'power',
    label: '功率',
    units: [
      { unit: 'W', factor: 1 },
      { unit: 'kW', factor: 1000 },
      { unit: 'MW', factor: 1_000_000 },
      { unit: 'PS', factor: 735.49875 },
      { unit: 'hp', factor: 745.699872 },
    ],
  },
  {
    id: 'pressure',
    label: '压力',
    units: [
      { unit: 'Pa', factor: 1 },
      { unit: 'kPa', factor: 1000 },
      { unit: 'MPa', factor: 1_000_000 },
      { unit: 'bar', factor: 100_000 },
      { unit: 'mbar', factor: 100 },
      { unit: 'psi', factor: 6894.757293 },
      { unit: 'atm', factor: 101_325 },
    ],
  },
  {
    id: 'ratio',
    label: '压比 / 无量纲比',
    units: [
      { unit: '1', factor: 1 },
      { unit: '-', factor: 1 },
    ],
  },
  {
    id: 'mass_flow',
    label: '质量流量',
    units: [
      { unit: 'kg/s', factor: 1 },
      { unit: 'g/s', factor: 0.001 },
      { unit: 'kg/h', factor: 1 / 3600 },
      { unit: 't/h', factor: 1000 / 3600 },
    ],
  },
  {
    id: 'volume_flow',
    label: '体积流量',
    units: [
      { unit: 'm³/s', factor: 1 },
      { unit: 'm³/h', factor: 1 / 3600 },
      { unit: 'L/s', factor: 0.001 },
      { unit: 'L/min', factor: 1 / 60000 },
      { unit: 'CFM', factor: 0.00047194745 },
    ],
  },
  {
    id: 'efficiency',
    label: '百分比 / 效率',
    units: [
      { unit: '%', factor: 1 },
      { unit: '1', factor: 100 },
      { unit: '‰', factor: 0.1 },
    ],
  },
  {
    id: 'bsfc',
    label: '比油耗 / 比能耗',
    units: [
      { unit: 'g/kWh', factor: 1 },
      { unit: 'kg/kWh', factor: 1000 },
      { unit: 'g/MJ', factor: 3.6 },
    ],
  },
  {
    id: 'temperature',
    label: '温度',
    units: [
      { unit: '°C', factor: 1, offset: 0 },
      { unit: 'K', factor: 1, offset: -273.15 },
      { unit: '°F', factor: 5 / 9, offset: -17.7777777778 },
    ],
  },
  {
    id: 'specific_enthalpy',
    label: '比焓 / 比能',
    units: [
      { unit: 'kJ/kg', factor: 1 },
      { unit: 'J/g', factor: 1 },
      { unit: 'kcal/kg', factor: 4.184 },
      { unit: 'Btu/lb', factor: 2.326 },
      { unit: 'kWh/kg', factor: 3600 },
    ],
  },
  {
    id: 'humidity',
    label: '含湿量 / 含湿率',
    units: [
      { unit: 'g/kg', factor: 1 },
      { unit: 'mg/kg', factor: 0.001 },
      { unit: 'kg/kg', factor: 1000 },
    ],
  },
  {
    id: 'current',
    label: '电流',
    units: [
      { unit: 'A', factor: 1 },
      { unit: 'mA', factor: 0.001 },
      { unit: 'kA', factor: 1000 },
    ],
  },
  {
    id: 'voltage',
    label: '电压',
    units: [
      { unit: 'V', factor: 1 },
      { unit: 'mV', factor: 0.001 },
      { unit: 'kV', factor: 1000 },
    ],
  },
  {
    id: 'frequency',
    label: '频率',
    units: [
      { unit: 'Hz', factor: 1 },
      { unit: 'kHz', factor: 1000 },
      { unit: '1/min', factor: 1 / 60 },
    ],
  },
  {
    id: 'force',
    label: '力',
    units: [
      { unit: 'N', factor: 1 },
      { unit: 'kN', factor: 1000 },
      { unit: 'kgf', factor: 9.80665 },
      { unit: 'lbf', factor: 4.4482216153 },
    ],
  },
  {
    id: 'velocity',
    label: '速度',
    units: [
      { unit: 'm/s', factor: 1 },
      { unit: 'mm/s', factor: 0.001 },
      { unit: 'km/h', factor: 1 / 3.6 },
      { unit: 'mph', factor: 0.44704 },
    ],
  },
  {
    id: 'angle',
    label: '角度',
    units: [
      { unit: '°', factor: 1 },
      { unit: 'rad', factor: 180 / Math.PI },
      { unit: 'rev', factor: 360 },
    ],
  },
  {
    id: 'length',
    label: '长度',
    units: [
      { unit: 'mm', factor: 1 },
      { unit: 'cm', factor: 10 },
      { unit: 'm', factor: 1000 },
      { unit: 'in', factor: 25.4 },
    ],
  },
  {
    id: 'mass',
    label: '质量',
    units: [
      { unit: 'kg', factor: 1 },
      { unit: 'g', factor: 0.001 },
      { unit: 'mg', factor: 0.000001 },
      { unit: 't', factor: 1000 },
    ],
  },
  {
    id: 'time',
    label: '时间',
    units: [
      { unit: 's', factor: 1 },
      { unit: 'ms', factor: 0.001 },
      { unit: 'min', factor: 60 },
      { unit: 'h', factor: 3600 },
    ],
  },
  {
    id: 'custom',
    label: '自定义量纲',
    units: [],
  },
];

function axis(quantity: string, name: string, unit: string): AxisMeta {
  return { quantity, name, unit };
}

export const MAP_PRESETS: MapPreset[] = [
  {
    id: 'engine',
    label: '发动机万有特性',
    description: '转速 · 扭矩 · 比油耗',
    labels: {
      x: axis('speed', '转速', 'rpm'),
      y: axis('torque', '扭矩', 'N·m'),
      z: axis('bsfc', '比油耗', 'g/kWh'),
    },
  },
  {
    id: 'motor',
    label: '电机效率 MAP',
    description: '转速 · 扭矩 · 效率',
    labels: {
      x: axis('speed', '转速', 'rpm'),
      y: axis('torque', '扭矩', 'N·m'),
      z: axis('efficiency', '效率', '%'),
    },
  },
  {
    id: 'enthalpy',
    label: '热焓图（压焓 h–p）',
    description: '比焓 · 压力 · 温度',
    labels: {
      x: axis('specific_enthalpy', '比焓', 'kJ/kg'),
      y: axis('pressure', '压力', 'kPa'),
      z: axis('temperature', '温度', '°C'),
    },
  },
  {
    id: 'enthalpy_moist',
    label: '焓湿图（空气 h–d）',
    description: '含湿量 · 温度 · 比焓',
    labels: {
      x: axis('humidity', '含湿量', 'g/kg'),
      y: axis('temperature', '温度', '°C'),
      z: axis('specific_enthalpy', '比焓', 'kJ/kg'),
    },
  },
  {
    id: 'compressor',
    label: '压气机特性',
    description: '质量流量 · 压比 · 效率',
    labels: {
      x: axis('mass_flow', '质量流量', 'kg/s'),
      y: axis('ratio', '压比', '1'),
      z: axis('efficiency', '效率', '%'),
    },
  },
  {
    id: 'pump',
    label: '泵 / 风机特性',
    description: '体积流量 · 压力 · 效率',
    labels: {
      x: axis('volume_flow', '体积流量', 'm³/h'),
      y: axis('pressure', '压力', 'kPa'),
      z: axis('efficiency', '效率', '%'),
    },
  },
  {
    id: 'thermal',
    label: '温度 / 热分布',
    description: '位置 · 时间 · 温度',
    labels: {
      x: axis('length', '位置', 'mm'),
      y: axis('time', '时间', 's'),
      z: axis('temperature', '温度', '°C'),
    },
  },
  {
    id: 'generic',
    label: '通用自定义',
    description: '任意 X / Y / Z',
    labels: {
      x: axis('custom', 'X', ''),
      y: axis('custom', 'Y', ''),
      z: axis('custom', 'Z', ''),
    },
  },
];

export function cloneLabels(labels: AxisLabels): AxisLabels {
  return {
    x: { ...labels.x },
    y: { ...labels.y },
    z: { ...labels.z },
  };
}

export function presetLabels(id: string): AxisLabels {
  const preset = MAP_PRESETS.find((item) => item.id === id) ?? MAP_PRESETS[0];
  return cloneLabels(preset.labels);
}

export function quantityGroup(id: string): QuantityGroup | undefined {
  return QUANTITY_GROUPS.find((item) => item.id === id);
}

export function quantityLabel(id: string): string {
  return quantityGroup(id)?.label ?? '自定义量纲';
}

export function defaultUnitForQuantity(id: string): string {
  return quantityGroup(id)?.units[0]?.unit ?? '';
}

export interface UnitConversion {
  factor: number;
  offset: number;
}

export function inferQuantity(unit: string): string {
  const trimmed = unit.trim();
  if (!trimmed) return 'custom';
  for (const group of QUANTITY_GROUPS) {
    if (group.units.some((item) => item.unit === trimmed)) return group.id;
  }
  return 'custom';
}

export function unitConversion(fromUnit: string, toUnit: string): UnitConversion | null {
  const from = fromUnit.trim();
  const to = toUnit.trim();
  if (from === to) return { factor: 1, offset: 0 };
  for (const group of QUANTITY_GROUPS) {
    const fromDef = group.units.find((item) => item.unit === from);
    const toDef = group.units.find((item) => item.unit === to);
    if (fromDef && toDef) {
      return {
        factor: fromDef.factor / toDef.factor,
        offset: ((fromDef.offset ?? 0) - (toDef.offset ?? 0)) / toDef.factor,
      };
    }
  }
  return null;
}

export function convertUnitValue(value: number, conversion: UnitConversion): number {
  return value * conversion.factor + conversion.offset;
}

export function formatConversion(conversion: UnitConversion): string {
  const factor = Number(conversion.factor.toPrecision(8));
  const offset = Number(conversion.offset.toPrecision(8));
  if (Math.abs(offset) < 1e-12) return `× ${factor}`;
  if (offset > 0) return `× ${factor} + ${offset}`;
  return `× ${factor} − ${Math.abs(offset)}`;
}
