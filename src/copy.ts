// Every player-facing line lives here. Keep it short enough to read at a glance:
// one idea per line, no internal jargon, no numbers that the UI does not show.

export type TowerCopy = {
  name: string;
  tag: string;
};

export const TOWERS: TowerCopy[] = [
  { name: "Arc Coil", tag: "Chain" },
  { name: "Mortar", tag: "Siege" },
  { name: "Rail Spike", tag: "Pierce" },
  { name: "Pylon", tag: "Control" },
];

export type EnemyCopy = {
  name: string;
};

export const ENEMIES: EnemyCopy[] = [
  { name: "Drudge" },
  { name: "Hound" },
  { name: "Bulwark" },
  { name: "Mote" },
  { name: "Cathedral" },
];

export type ContractCopy = {
  name: string;
};

export const CONTRACTS: ContractCopy[] = [
  { name: "Cinder Survey" },
  { name: "Drowned Line" },
  { name: "Glass Vigil" },
];

export const DISTRICTS = [
  { name: "Switchyard", face: 0 },
  { name: "Coldwater", face: 1 },
  { name: "Ashfall", face: 2 },
  { name: "Verdant", face: 3 },
  { name: "Aurora", face: 4 },
  { name: "Umbral", face: 5 },
] as const;

export const COPY = {
  brand: "Brass Meridian",
  mode: "Open Frontier",
  boot: "Waking the line.",
  bootFail: "Could not start. Reload.",
  startLead: "The Switchyard is the last gate. Keep it standing.",
  begin: "Begin the watch",
  continue: "Continue",
  newRun: "New run",
  defeatTitle: "The line broke.",
  defeatLead: "Rebuild the Switchyard. The frontier keeps coming.",
  rebuild: "Rebuild",
  keepWatching: "Keep watching",
  build: "Build",
  city: "City",
  intel: "Intel",
  map: "Map",
  frontier: "Frontier",
  contracts: "Expeditions",
  contractFee: "Fee",
  contractPay: "Pays",
  contractRelic: "Relics",
  contractStart: "Launch",
  contractActive: "Run live",
  contractLeg: "Leg",
  contractDone: "Surveyed",
  contractNew: "New ground",
  contractNeed: "Need brass for the fee.",
  contractBusy: "Finish the wave first.",
  contractRun: "Expedition launched.",
  contractWon: "Expedition paid out.",
  contractLost: "Expedition lost. No pay.",
  marshPay: "Reed sold.",
  marshDone: "Marsh changed.",
  line: "Shell line",
  lineRule: "Core rule",
  lineSent: "Convoy left the line.",
  survey: "Survey map",
  surveyPlaceholder: "Paste a survey file",
  surveyLoad: "Validate and load",
  surveyExample: "Load example",
  surveyRestore: "Restore Ashfall",
  surveyNone: "Authored Ashfall.",
  surveyCustom: "Survey loaded",
  surveyRestored: "Ashfall restored.",
  surveyBad: "Survey refused",
  surveyNeedEmpty: "Clear Ashfall towers first.",
  surveyBudget: "Rubble budget",
  surveyBy: "By",
  here: "Here",
  travel: "Travel",
  worldFace: "Face",
  worldSeat: "Seat",
  worldEdge: "A live wave pins the face.",
  worldMoved: "Seat moved.",
  raid: "Raid",
  raidHeld: "Raid met. Clear bonus.",
  raidHit: "Raid leaked at",
  traveled: "Arrived at",
  close: "Close",
  brass: "Brass",
  ingots: "Ingots",
  core: "Core",
  wave: "Wave",
  buildPhase: "Build phase",
  broken: "Broken",
  sendNow: "Send now",
  paused: "Paused",
  speed: "Speed",
  sound: "Sound",
  soundOn: "Sound on.",
  soundOff: "Sound off.",
  save: "Save now",
  saved: "Saved.",
  reset: "Start over",
  resetAsk: "Start over?",
  placement: "Tap a plot to place",
  cancel: "Cancel",
  range: "Range",
  damage: "Damage",
  rate: "Shot",
  slow: "Slow",
  upgrade: "Upgrade",
  sell: "Sell",
  maxed: "Maxed",
  place: "Place",
  repair: "Repair core",
  repairFull: "Core is whole.",
  towers: "Towers",
  kills: "Kills",
  score: "Score",
  waveReport: "Wave report",
  incoming: "Incoming",
  open: "Open",
  waveSent: "Wave called early.",
  repaired: "Core repaired.",
  built: "Raised",
  sold: "Tower sold.",
  upgraded: "Tower upgraded.",
  cityBuilt: "City works upgraded.",
  saveFailed: "Save failed.",
  loadFailed: "That save could not be read.",
  loaded: "Save loaded.",
  fresh: "Fresh frontier.",
  pausedToast: "Paused.",
  resumedToast: "Running.",
  speedToast: "Speed",
} as const;
