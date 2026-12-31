package org.acme;

import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.NotNull;
import org.eclipse.microprofile.openapi.annotations.media.Schema;
import tools.jackson.databind.JsonNode;

public record Item(
        @NotBlank String title,
        @NotNull @Schema(description = "free-form content") JsonNode content,
        JsonNode notes) {}
