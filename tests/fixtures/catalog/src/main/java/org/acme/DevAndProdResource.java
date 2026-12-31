package org.acme;

import io.quarkus.arc.profile.IfBuildProfile;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;

@Path("/dev-and-prod")
@IfBuildProfile(allOf = {"dev", "prod"})
public class DevAndProdResource {

    @GET
    public String read() {
        return "";
    }
}
