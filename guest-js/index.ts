import { invoke } from "@tauri-apps/api/core";

export type Service = {
  label: string;
  port: number;
};

export async function getServices(): Promise<Service[]> {
  return await invoke("plugin:httpd|get_services");
}

export async function stopService(label: string,): Promise<Service[]> {
  return await invoke("plugin:httpd|stop_service", { label });
}

export async function listenStatic(
  label: string,
  port: number,
  root: string,
): Promise<Service[]> {
  return await invoke("plugin:httpd|listen_static", { label, port, root });
}
