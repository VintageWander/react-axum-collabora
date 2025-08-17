import { API_URL } from "@/global/types/api";
import type { JsonResponse } from "@/global/types/JsonResponse";
import { useMutation, useQueryClient } from "@tanstack/react-query";

export const useUploadFile = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (file: File) => {
      const formData = new FormData();
      formData.append("file", file);

      const response = await fetch(`${API_URL}/files`, {
        credentials: "include",
        method: "POST",
        body: formData,
      });

      const jsonResponse: JsonResponse<null> = await response.json();
      if (jsonResponse.code >= 400) throw jsonResponse;
      return jsonResponse.data;
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["files"] });
    },
  });
};
