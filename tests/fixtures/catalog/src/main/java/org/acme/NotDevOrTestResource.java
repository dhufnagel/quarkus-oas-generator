package org.acme;

import io.quarkus.arc.profile.UnlessBuildProfile;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;

@Path("/not-dev-or-test")
@UnlessBuildProfile(anyOf = {"dev", "test"})
public class NotDevOrTestResource {

    @GET
    public String read() {
        return "";
    }
}
