package org.acme;

import com.fasterxml.jackson.databind.JsonNode;
import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.NotNull;
import org.eclipse.microprofile.openapi.annotations.media.Schema;

public record Item(
        @NotBlank String title,
        @NotNull @Schema(description = "free-form content") JsonNode content,
        JsonNode notes) {}
