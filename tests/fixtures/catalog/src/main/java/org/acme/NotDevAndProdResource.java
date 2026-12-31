package org.acme;

import io.quarkus.arc.profile.UnlessBuildProfile;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;

@Path("/not-dev-and-prod")
@UnlessBuildProfile(allOf = {"dev", "prod"})
public class NotDevAndProdResource {

    @GET
    public String read() {
        return "";
    }
}
