import { API_URL } from "@/global/types/api";
import type { JsonResponse } from "@/global/types/JsonResponse";
import { useQuery } from "@tanstack/react-query";
import type { User } from "../models/User";

export const useProfile = () =>
  useQuery({
    queryKey: ["users", "me"],
    queryFn: async () => {
      const response = await fetch(`${API_URL}/users/me`, {
        credentials: "include",
        headers: { "Content-Type": "application/json" },
      });

      const jsonResponse: JsonResponse<User> = await response.json();
      if (jsonResponse.code >= 400) throw jsonResponse;
      return jsonResponse.data;
    },
  });
