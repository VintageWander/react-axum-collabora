import { API_URL } from "@/global/types/api";
import type { JsonResponse } from "@/global/types/JsonResponse";
import { useQuery } from "@tanstack/react-query";
import type { File } from "../models/File";

export const useGetFiles = () =>
  useQuery({
    queryKey: ["files"],
    queryFn: async () => {
      const response = await fetch(`${API_URL}/files`, {
        credentials: "include",
        headers: { "Content-Type": "application/json" },
      });

      const jsonResponse: JsonResponse<File[]> = await response.json();
      if (jsonResponse.code >= 400) throw jsonResponse;
      return jsonResponse.data;
    },
  });

export const useGetFileCollaboraUrl = (fileId: string) =>
  useQuery({
    refetchOnMount: false,
    refetchOnWindowFocus: false,
    refetchOnReconnect: false,
    queryKey: ["files", fileId, "collabora"],
    queryFn: async () => {
      const response = await fetch(`${API_URL}/files/${fileId}/collabora`, {
        credentials: "include",
        headers: { "Content-Type": "application/json" },
      });

      const jsonResponse: JsonResponse<string> = await response.json();
      if (jsonResponse.code >= 400) throw jsonResponse;
      return jsonResponse.data;
    },
  });
