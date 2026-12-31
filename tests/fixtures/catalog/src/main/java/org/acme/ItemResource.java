package org.acme;

import io.quarkus.security.Authenticated;
import jakarta.annotation.security.RolesAllowed;
import jakarta.validation.Valid;
import jakarta.ws.rs.DELETE;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.POST;
import jakarta.ws.rs.PUT;
import jakarta.ws.rs.Path;
import java.util.List;
import org.eclipse.microprofile.openapi.annotations.parameters.Parameter;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import org.jboss.resteasy.reactive.RestCookie;
import org.jboss.resteasy.reactive.RestPath;
import org.jboss.resteasy.reactive.RestQuery;

@Path("/items")
public class ItemResource {

    @GET
    public List<Item> listItems(@Parameter(hidden = false) @RestQuery String text) {
        return List.of();
    }

    @POST
    @RolesAllowed({Roles.EDITOR, "admin"})
    public Item createItem(@Valid Item item) {
        return item;
    }

    @PUT
    @Path("/{id}")
    @Authenticated
    public void replaceItem(
            @RestPath String id, @Parameter(hidden = true) @RestCookie("session") String session, @Valid Item item) {}

    @DELETE
    @Path("/{id}")
    @RolesAllowed("admin")
    @Tag(name = "Maintenance")
    public void deleteItem(@RestPath String id) {}
}
