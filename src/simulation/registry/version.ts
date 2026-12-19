import versionData from "../../../version.json";

export interface AppVersionMeta {
  name: string;
  banglaName: string;
  version: string;
  channel: string;
  phase: string;
  artifactPrefix: string;
  releaseSetup: string;
  releaseArtifact: string;
  releaseArchive: string;
}

export const APP_VERSION: AppVersionMeta = versionData;
